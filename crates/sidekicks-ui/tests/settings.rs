// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The Settings panel driven like a person would (#36): the file in the editor, its problems
//! as it is typed, Save refused while it is invalid, Revert, Open… and the recent files; and
//! the file edited outside, followed through `config:changed` (#170).

mod support;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use sidekicks_app::config::{
    ConfigOptions, ConfigService, Environment, Location, PreferencesStore, Source,
};
use sidekicks_app::events::{CoreEvent, channel};
use sidekicks_ui::bridge::drain_events;
use sidekicks_ui::i18n::{Language, provide_language};
use sidekicks_ui::settings::{SettingsPanelProps, provide_settings};
use sidekicks_ui::theme::SidekicksThemeProps;
use support::Harness;
use zgui::prelude::*;
use zgui::view;
use zgui::vocab::{Key, NamedKey, SemanticFlags};

/// Valid and without warnings: an sbx agent whose program exists.
const VALID: &str = "version: 1\nagents:\n  - {name: alice, command: /bin/sh, runtime: {type: sbx, sandbox: alice}}\n";

/// The panel mounted on a file of a folder of its own, removed with the panel.
struct Panel {
    harness: Harness,
    folder: PathBuf,
    path: PathBuf,
    language: RwSignal<Language>,
    service: Arc<ConfigService>,
}

fn mounted(content: &str) -> Panel {
    static MOUNTED: AtomicU32 = AtomicU32::new(0);
    let folder = std::env::temp_dir().join(format!(
        "sidekicks-ui-settings-{}-{}",
        std::process::id(),
        MOUNTED.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&folder).unwrap();
    let path = write(&folder, "config.yaml", content);
    let options = ConfigOptions {
        preferences: Some(PreferencesStore::new(folder.join("preferences.json"))),
        ..ConfigOptions::default()
    };
    let location = Location {
        path: path.clone(),
        source: Source::Flag,
    };
    let (emitter, receiver) = channel::<CoreEvent>();
    let service = ConfigService::new(location, Environment::default(), Arc::new(emitter), options);
    let mut language = None;
    let provided = service.clone();
    let harness = Harness::mount(|| {
        let signal = RwSignal::new(Language::English);
        language = Some(signal);
        provide_language(signal);
        let settings = provide_settings(provided);
        drain_events(receiver, move |batch| settings.apply(&batch));
        view! { SidekicksTheme { SettingsPanel() } }
    });
    Panel {
        harness,
        folder,
        path,
        language: language.expect("mounted"),
        service,
    }
}

/// Writes `content` to the file `name` of `folder`.
fn write(folder: &std::path::Path, name: &str, content: &str) -> PathBuf {
    let path = folder.join(name);
    fs::write(&path, content).unwrap();
    path
}

impl Drop for Panel {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
    }
}

impl Panel {
    fn editor(&self) -> support::Node {
        self.harness
            .by_label("Configuration file")
            .expect("the editor is named")
    }

    /// Types `text` at the start of the file.
    fn type_text(&self, text: &str) {
        let editor = self.editor();
        for character in text.chars() {
            let key = if character == '\n' {
                Key::Named(NamedKey::Enter)
            } else {
                Key::character(character.to_string())
            };
            self.harness.window.dispatcher().key(editor, key);
        }
        self.harness.frame();
    }

    /// Types `text` in the path field.
    fn type_path(&self, text: &str) {
        let field = self
            .harness
            .by_label("Path of a configuration file")
            .expect("the path field");
        for character in text.chars() {
            let key = Key::character(character.to_string());
            self.harness.window.dispatcher().key(field, key);
            self.harness.frame();
        }
        self.harness.frame();
    }

    fn save_enabled(&self) -> bool {
        let save = self.harness.by_label("Save").expect("a Save button");
        let tree = self.harness.window.dom.tree();
        !tree
            .semantics(save)
            .is_some_and(|semantics| semantics.flags.contains(SemanticFlags::DISABLED))
    }
}

#[test]
fn the_file_is_shown_and_valid() {
    let panel = mounted(VALID);
    let text = panel.harness.text();
    assert!(text.contains(&panel.path.display().to_string()), "{text}");
    assert!(text.contains("No problem"), "{text}");
    assert!(!panel.save_enabled(), "nothing to save yet");
}

#[test]
fn a_problem_is_listed_with_its_line_and_save_is_disabled() {
    let panel = mounted(VALID);
    // `#version: 1`: the version is now a comment, and missing.
    panel.type_text("#");
    let text = panel.harness.text();
    assert!(text.contains("the key \"version\" is missing"), "{text}");
    assert!(!panel.save_enabled());

    panel.language.set(Language::French);
    assert!(
        panel
            .harness
            .text()
            .contains("il manque la clé « version »")
    );
}

#[test]
fn a_valid_change_is_saved_as_typed() {
    let panel = mounted(VALID);
    panel.type_text("# mine\n");
    assert!(panel.save_enabled(), "{}", panel.harness.text());
    assert!(panel.harness.click_label("Save"));
    assert_eq!(
        fs::read_to_string(&panel.path).unwrap(),
        format!("# mine\n{VALID}")
    );
    assert!(panel.harness.text().contains("Saved."));
    assert!(!panel.save_enabled());
}

#[test]
fn revert_puts_the_file_back() {
    let panel = mounted(VALID);
    panel.type_text("#");
    assert!(panel.harness.click_label("Revert"));
    assert!(panel.harness.text().contains("No problem"));
    assert!(!panel.save_enabled());
    assert_eq!(fs::read_to_string(&panel.path).unwrap(), VALID);
}

#[test]
fn open_switches_to_another_file_and_remembers_it() {
    let panel = mounted(VALID);
    let other = write(&panel.folder, "other.yaml", "version: 1\nagents: []\n");
    panel.type_path(&other.display().to_string());
    assert!(panel.harness.click_label("Open…"));
    let text = panel.harness.text();
    assert!(text.contains(&other.display().to_string()), "{text}");
    let recent = format!("Open {}", other.display());
    assert!(panel.harness.by_label(&recent).is_some(), "{text}");
    assert!(panel.harness.click_label(&recent), "a recent file opens");
    assert!(panel.harness.text().contains("No problem"));
}

#[test]
fn a_missing_file_is_not_opened() {
    let panel = mounted(VALID);
    panel.type_path("/nowhere/config.yaml");
    panel.harness.click_label("Open…");
    let text = panel.harness.text();
    assert!(
        text.contains("Sidekicks cannot read the configuration file /nowhere/config.yaml."),
        "{text}"
    );
    assert!(text.contains("or open another configuration"), "{text}");
    assert_eq!(panel.harness.by_role(zgui::vocab::Role::Alert).len(), 1);
    assert!(text.contains(&panel.path.display().to_string()));
}

#[test]
fn without_a_service_the_panel_says_what_it_will_hold() {
    let harness = Harness::mount(|| view! { SettingsPanel() });
    assert!(
        harness
            .text()
            .contains("The configuration file will be edited here.")
    );
}

impl Panel {
    /// Writes `content` to the file as another editor would, and lets `config:changed` reach the
    /// panel through the bridge (the watcher's reload, done here at once).
    fn edit_outside(&self, content: &str) {
        fs::write(&self.path, content).unwrap();
        self.service.reload();
        self.harness.frame();
        self.harness.frame();
    }
}

#[test]
fn the_panel_follows_an_outside_edit_when_nothing_is_unsaved() {
    let panel = mounted(VALID);
    assert!(panel.harness.text().contains("No problem"));
    panel.edit_outside("version: 1\nagents: 3\n");
    let text = panel.harness.text();
    assert!(
        !text.contains("No problem"),
        "the new text is checked: {text}"
    );
    assert!(
        !panel.save_enabled(),
        "nothing unsaved: the editor shows the file"
    );
}

#[test]
fn an_outside_edit_keeps_the_unsaved_text() {
    let panel = mounted(VALID);
    panel.type_text("# mine\n");
    assert!(panel.save_enabled());
    panel.edit_outside("version: 1\nagents: 3\n");
    let text = panel.harness.text();
    assert!(
        text.contains("No problem"),
        "the person's text stays: {text}"
    );
    assert!(panel.save_enabled(), "still unsaved");
    assert!(panel.harness.click_label("Save"));
    assert_eq!(
        fs::read_to_string(&panel.path).unwrap(),
        format!("# mine\n{VALID}")
    );
}

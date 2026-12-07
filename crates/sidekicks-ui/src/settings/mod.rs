// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The Settings panel: the configuration file in a YAML editor, checked as it is typed by the
//! loader of `sidekicks-config`, saved only when valid, and the files to switch to (ADR 0008,
//! decisions 9 and 10).
//!
//! The panel shows the file of the [`ConfigService`] provided with [`provide_settings`]; without
//! one it says what it will hold. The editor only displays: the problems, their lines and their
//! messages come from the service. Given `config:changed` ([`Settings::apply`]), the panel
//! follows the file when it changes outside (another editor, Open…): it shows the new text
//! unless the person has unsaved changes, which it keeps.

mod files;
mod panel;
mod problems;
mod style;

use std::path::Path;
use std::sync::Arc;

use sidekicks_app::config::{ConfigService, Language as FileLanguage, Problem};
use sidekicks_app::events::CoreEvent;
use zgui::prelude::*;
use zgui::reactive::{provide_context, use_context};

pub use panel::{SettingsPanel, SettingsPanelProps};
pub use style::SETTINGS_CSS;

use crate::i18n::Language;

/// The configuration the Settings panel edits, provided once by the application
/// ([`provide_settings`]), and what `config:changed` said of it.
///
/// ```no_run
/// # fn wire(service: std::sync::Arc<sidekicks_app::config::ConfigService>,
/// #         receiver: sidekicks_app::events::EventReceiver<sidekicks_app::events::CoreEvent>) {
/// use sidekicks_ui::bridge::drain_events;
/// use sidekicks_ui::settings::provide_settings;
///
/// let settings = provide_settings(service);
/// drain_events(receiver, move |batch| settings.apply(&batch));
/// # }
/// ```
#[derive(Clone, Copy)]
pub struct Settings {
    service: StoredValue<Arc<ConfigService>>,
    /// Counts the `config:changed` received: the panel follows it.
    changes: RwSignal<u64>,
    /// The file name of the configuration in use.
    file: RwSignal<Option<String>>,
}

impl Settings {
    /// The file name of the configuration in use (tracked), for the status bar.
    #[must_use]
    pub fn file(&self) -> Option<String> {
        self.file.get()
    }

    /// How many times the configuration changed since the panel was provided (tracked).
    #[must_use]
    pub fn changes(&self) -> u64 {
        self.changes.get()
    }

    /// Takes `config:changed` into account: the file name, and the panel follows the file.
    pub fn apply(&self, events: &[CoreEvent]) {
        let last = events.iter().rev().find_map(|event| match event {
            CoreEvent::ConfigChanged(changed) => Some(changed),
            _ => None,
        });
        if let Some(changed) = last {
            self.file.set(file_name(Path::new(&changed.path)));
            self.changes.update(|count| *count += 1);
        }
    }

    fn service(&self) -> Arc<ConfigService> {
        self.service.get_value()
    }
}

/// The file name of `path`.
fn file_name(path: &Path) -> Option<String> {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

/// Makes `service` the configuration the Settings panel below edits, and returns it for the
/// events ([`Settings::apply`]) and the status bar ([`Settings::file`]).
pub fn provide_settings(service: Arc<ConfigService>) -> Settings {
    let settings = Settings {
        file: RwSignal::new(file_name(&service.location().path)),
        service: StoredValue::new(service),
        changes: RwSignal::new(0),
    };
    provide_context(settings);
    settings
}

/// What was provided with [`provide_settings`], if anything.
fn use_settings() -> Option<Settings> {
    use_context::<Settings>()
}

/// The service provided with [`provide_settings`], if any.
fn settings_service() -> Option<Arc<ConfigService>> {
    use_settings().map(|settings| settings.service())
}

/// Whether the text can be saved: it differs from the file and has no error (warnings do not
/// prevent saving, ADR 0008 decision 9).
///
/// ```
/// use sidekicks_ui::settings::can_save;
///
/// assert!(can_save("version: 1\nagents: []\n", "", &[]));
/// assert!(!can_save("same", "same", &[]));
/// ```
#[must_use]
pub fn can_save(text: &str, saved: &str, problems: &[Problem]) -> bool {
    text != saved && problems.iter().all(Problem::is_warning)
}

/// A problem as the panel lists it, in `language`: `line 4 — agents[0].comand: …`.
///
/// ```
/// use sidekicks_app::config::{Problem, ProblemKind};
/// use sidekicks_ui::i18n::Language;
/// use sidekicks_ui::settings::describe;
///
/// let problem = Problem { line: 2, column: 1, path: String::new(), kind: ProblemKind::Empty };
/// assert!(describe(&problem, Language::French).starts_with("ligne 2"));
/// ```
#[must_use]
pub fn describe(problem: &Problem, language: Language) -> String {
    let language = match language {
        Language::English => FileLanguage::En,
        Language::French => FileLanguage::Fr,
    };
    problem.describe(language)
}

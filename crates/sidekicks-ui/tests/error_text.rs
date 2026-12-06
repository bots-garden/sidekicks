// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! `ErrorText` (issue #52): an error in plain words, what to do, the technical text folded;
//! an unknown error as it is; named and announced for a screen reader; in the language in force.

mod support;

use sidekicks_app::errors::Explanation;
use sidekicks_ui::errors::{ErrorTextProps, explain};
use sidekicks_ui::i18n::{Language, provide_language};
use support::Harness;
use zgui::prelude::*;
use zgui::view;
use zgui::vocab::Role;

const MISSING: &str = "Sidekicks could not start `mm`: No such file or directory (os error 2)";

struct Shown {
    harness: Harness,
    error: RwSignal<Option<Explanation>>,
    language: RwSignal<Language>,
}

fn shown(error: Option<&str>, alert: bool) -> Shown {
    let mut handles = None;
    let initial = error.map(explain);
    let harness = Harness::mount(|| {
        let language = RwSignal::new(Language::English);
        provide_language(language);
        let error = RwSignal::new(initial);
        handles = Some((error, language));
        let signal = Signal::derive(move || error.get());
        view! { ErrorText(error = signal, alert = alert) }
    });
    let (error, language) = handles.expect("mounted");
    Shown {
        harness,
        error,
        language,
    }
}

impl Shown {
    /// The role and the name of the error's element.
    fn semantics(&self) -> Option<(Role, String)> {
        let tree = self.harness.window.dom.tree();
        self.harness.nodes().into_iter().find_map(|node| {
            let semantics = tree.semantics(node)?;
            let label = semantics.label?;
            label
                .starts_with("Err")
                .then(|| (semantics.role, label.to_string()))
        })
    }
}

#[test]
fn a_known_error_says_what_went_wrong_and_what_to_do() {
    let shown = shown(Some(MISSING), true);
    let text = shown.harness.text();
    assert!(text.contains("The program mm cannot be found."), "{text}");
    assert!(
        text.contains("write its full path in the agent's command"),
        "{text}"
    );
    assert!(text.contains("Technical details"), "{text}");
    assert_eq!(
        shown.harness.expanded("Technical details"),
        Some(false),
        "the technical text starts folded"
    );
    assert_eq!(
        shown.semantics(),
        Some((
            Role::Alert,
            "Error: The program mm cannot be found.".to_owned()
        ))
    );
}

#[test]
fn the_technical_text_unfolds() {
    let shown = shown(Some(MISSING), true);
    assert!(shown.harness.click_label("Technical details"));
    assert_eq!(shown.harness.expanded("Technical details"), Some(true));
    let text = shown.harness.text();
    assert!(
        text.contains("No such file or directory (os error 2)"),
        "{text}"
    );
}

#[test]
fn an_unknown_error_is_shown_as_it_is() {
    let shown = shown(Some("the moon is in the way"), true);
    let text = shown.harness.text();
    assert!(text.contains("the moon is in the way"), "{text}");
    assert!(!text.contains("Technical details"), "{text}");
    assert_eq!(
        shown.semantics(),
        Some((Role::Alert, "Error: the moon is in the way".to_owned()))
    );
}

#[test]
fn nothing_is_shown_without_an_error_and_it_follows_the_error() {
    let shown = shown(None, true);
    assert!(shown.semantics().is_none());
    assert_eq!(shown.harness.text().trim(), "");
    shown.error.set(Some(explain("unknown agent: zoe")));
    assert!(
        shown
            .harness
            .text()
            .contains("The agent zoe is not in the configuration.")
    );
    shown.error.set(None);
    assert!(!shown.harness.text().contains("zoe"));
}

#[test]
fn an_error_of_the_history_is_a_named_group() {
    let shown = shown(Some("the agent stopped"), false);
    assert_eq!(
        shown.semantics(),
        Some((
            Role::Group,
            "Error: The agent stopped unexpectedly.".to_owned()
        ))
    );
}

#[test]
fn the_texts_follow_the_language() {
    let shown = shown(Some(MISSING), true);
    shown.language.set(Language::French);
    let text = shown.harness.text();
    assert!(text.contains("Le programme mm est introuvable."), "{text}");
    assert!(text.contains("Détails techniques"), "{text}");
    assert_eq!(
        shown.semantics().map(|(_, name)| name),
        Some("Erreur : Le programme mm est introuvable.".to_owned())
    );
}

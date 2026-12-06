// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`ProblemList`]: the problems of the text being edited, each with its line and key, in the
//! language of the interface, and what the last action gave.

use zgui::prelude::*;

use super::describe;
use super::panel::{Draft, Notice};
use crate::i18n::{Language, Text, language, tr};

/// The text of a notice in `language`.
fn notice_text(notice: &Notice, language: Language) -> String {
    match notice {
        Notice::Saved => Text::SettingsSaved.render(language, &[]),
        Notice::SaveFailed(error) => Text::SettingsSaveFailed.render(language, &[("error", error)]),
        Notice::OpenFailed { file, error } => {
            Text::SettingsOpenFailed.render(language, &[("file", file), ("error", error)])
        }
    }
}

/// The problems of `draft` described in `language`, numbered (two identical lines stay two).
fn described(draft: Draft, language: Language) -> Vec<(usize, String)> {
    draft.problems.with(|problems| {
        problems
            .iter()
            .map(|problem| describe(problem, language))
            .enumerate()
            .collect()
    })
}

/// The problems of the panel's text, or "no problem"; then the notice of the last action.
#[component]
#[must_use]
pub(super) fn ProblemList() -> impl IntoView {
    let draft = Draft::current();
    let shown = language();
    let listed = shown.clone();
    let notice = move || {
        draft
            .notice
            .with(|notice| notice.as_ref().map(|notice| notice_text(notice, shown())))
            .unwrap_or_default()
    };
    view! {
        column(class = "sk-settings-problems", a11y:label = tr(Text::SettingsProblems)) {
            if move || draft.problems.with(Vec::is_empty) {
                text(class = "sk-settings-valid") {{tr(Text::SettingsValid)}}
            }
            for line in move || described(draft, listed()), key = |line: &(usize, String)| line.clone() {
                text(class = "sk-settings-problem") {{line.1}}
            }
            text(class = "sk-settings-notice") {{notice}}
        }
    }
}

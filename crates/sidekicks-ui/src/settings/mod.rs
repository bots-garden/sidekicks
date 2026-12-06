// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The Settings panel: the configuration file in a YAML editor, checked as it is typed by the
//! loader of `sidekicks-config`, saved only when valid, and the files to switch to (ADR 0008,
//! decisions 9 and 10).
//!
//! The panel shows the file of the [`ConfigService`] provided with [`provide_settings`]; without
//! one it says what it will hold. The editor only displays: the problems, their lines and their
//! messages come from the service.

mod files;
mod panel;
mod problems;
mod style;

use std::sync::Arc;

use sidekicks_app::config::{ConfigService, Language as FileLanguage, Problem};
use zgui::reactive::{provide_context, use_context};

pub use panel::{SettingsPanel, SettingsPanelProps};
pub use style::SETTINGS_CSS;

use crate::i18n::Language;

/// The service the Settings panel edits, provided once by the application.
#[derive(Clone)]
struct SettingsContext(Arc<ConfigService>);

/// Makes `service` the configuration the Settings panel below edits.
pub fn provide_settings(service: Arc<ConfigService>) {
    provide_context(SettingsContext(service));
}

/// The service provided with [`provide_settings`], if any.
fn settings_service() -> Option<Arc<ConfigService>> {
    use_context::<SettingsContext>().map(|context| context.0)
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

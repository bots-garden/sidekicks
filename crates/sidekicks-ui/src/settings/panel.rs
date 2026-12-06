// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`SettingsPanel`]: the file's path, the editor, its problems, Save and Revert, and the files
//! to switch to.

use std::path::Path;
use std::sync::Arc;

use sidekicks_app::config::{ConfigService, Problem};
use sidekicks_app::errors::{ErrorKind, Explanation};
use zgui::prelude::*;
use zgui::reactive::{RenderEffect, provide_context, use_context};
use zgui_editor::{EditorEvent, EditorHandle, GutterMark};
use zgui_ui::prelude::*;

use super::files::OpenFilesProps;
use super::problems::ProblemListProps;
use super::{Settings, can_save, use_settings};
use crate::i18n::{Text, tr};

#[allow(unused_imports)]
use zgui_editor::{Editor, EditorProps};

/// The gutter layer of the problems.
const PROBLEM_MARKS: &str = "problems";

/// What the panel says after an action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    /// The text was written.
    Saved,
    /// The text could not be written, or another file could not be opened: why, explained.
    Failed(Explanation),
}

/// The state of the panel: the text being edited, the text of the file, the problems of the
/// text. Every part is a signal, so the whole is `Copy` and moves into each handler.
#[derive(Clone, Copy)]
pub(super) struct Draft {
    /// The text in the editor.
    pub(super) text: RwSignal<String>,
    /// The text of the file, as last read or saved.
    pub(super) saved: RwSignal<String>,
    /// The problems of `text`.
    pub(super) problems: RwSignal<Vec<Problem>>,
    /// What the last action gave.
    pub(super) notice: RwSignal<Option<Notice>>,
    /// The file shown.
    pub(super) path: RwSignal<String>,
    /// The editor, once mounted.
    editor: RwSignal<Option<EditorHandle>, LocalStorage>,
}

impl Draft {
    fn new() -> Self {
        Self {
            text: RwSignal::new(String::new()),
            saved: RwSignal::new(String::new()),
            problems: RwSignal::new(Vec::new()),
            notice: RwSignal::new(None),
            path: RwSignal::new(String::new()),
            editor: RwSignal::new_local(None),
        }
    }

    /// The state of the panel being built (provided by [`SettingsPanel`]).
    ///
    /// # Panics
    ///
    /// Outside a Settings panel: its parts are only built by it.
    pub(super) fn current() -> Self {
        use_context::<Self>().expect("built inside the Settings panel")
    }

    /// Reads the file of `service` into the editor.
    pub(super) fn load(self, service: &ConfigService) {
        let content = service.content().unwrap_or_default();
        self.path.set(service.location().path.display().to_string());
        self.saved.set(content.clone());
        if let Some(editor) = self.editor.get_untracked() {
            editor.set_text(&content);
        }
        self.checked(service, content);
    }

    /// The file changed outside the panel (another editor, Open…): shows it again, unless the
    /// person has unsaved changes in the same file, which are kept.
    fn follow(self, service: &ConfigService) {
        let path = service.location().path.display().to_string();
        let switched = path != self.path.get_untracked();
        let unsaved = self.text.get_untracked() != self.saved.get_untracked();
        if switched {
            self.notice.set(None);
        } else if unsaved {
            return;
        }
        let content = service.content().unwrap_or_default();
        // The same text is not set again: the cursor stays where it is.
        if switched || content != self.saved.get_untracked() {
            self.load(service);
        }
    }

    /// The editor's text changed: check it.
    fn edited(self, service: &ConfigService) {
        let Some(editor) = self.editor.get_untracked() else {
            return;
        };
        let text = editor.query(|snapshot| snapshot.rope().to_string());
        self.checked(service, text);
    }

    fn checked(self, service: &ConfigService, text: String) {
        let problems = service.check(&text);
        if let Some(editor) = self.editor.get_untracked() {
            editor.set_gutter_marks(PROBLEM_MARKS, marks(&problems));
        }
        self.problems.set(problems);
        self.text.set(text);
    }

    fn save(self, service: &ConfigService) {
        let text = self.text.get_untracked();
        match service.save(&text) {
            Ok(()) => {
                self.saved.set(text);
                self.notice.set(Some(Notice::Saved));
            }
            Err(error) => {
                let problems = error.problems().to_vec();
                if !problems.is_empty() {
                    self.problems.set(problems);
                }
                self.notice
                    .set(Some(Notice::Failed(Explanation::from(&error))));
            }
        }
    }

    /// Switches to the file at `path`.
    pub(super) fn open(self, service: &Arc<ConfigService>, path: &Path) {
        let result = if path.is_file() {
            service.open(path)
        } else {
            Err(std::io::Error::from(std::io::ErrorKind::NotFound))
        };
        match result {
            Ok(()) => {
                self.notice.set(None);
                self.load(service);
            }
            Err(error) => self.notice.set(Some(Notice::Failed(Explanation::new(
                ErrorKind::ConfigUnreadable,
                vec![("file", path.display().to_string())],
                error.to_string(),
            )))),
        }
    }
}

/// A mark in the gutter beside each line with a problem.
fn marks(problems: &[Problem]) -> Vec<GutterMark> {
    problems
        .iter()
        .filter(|problem| problem.line > 0)
        .map(|problem| {
            let (text, paint) = if problem.is_warning() {
                ("!", "sk-settings-warning")
            } else {
                ("●", "sk-settings-error")
            };
            GutterMark::new(problem.line - 1, text, paint)
        })
        .collect()
}

/// Makes the panel follow each `config:changed` given to `settings`.
fn follow_changes(settings: Settings, draft: Draft) {
    let following = RenderEffect::new(move |seen: Option<u64>| {
        let changes = settings.changes();
        if seen.is_some_and(|seen| seen != changes) {
            draft.follow(&settings.service());
        }
        changes
    });
    on_cleanup_local(move || drop(following));
}

/// The Settings panel. It edits the file of the service provided with
/// [`provide_settings`](super::provide_settings); without one it says what it will hold. It
/// follows the file when it changes outside, unless the person has unsaved changes.
#[component]
#[must_use]
pub fn SettingsPanel() -> impl IntoView {
    let Some(settings) = use_settings() else {
        return AnyView::new(view! {
            text(class = "sk-placeholder") {{tr(Text::SettingsPlaceholder)}}
        });
    };
    let service = settings.service();
    let draft = Draft::new();
    provide_context(draft);
    follow_changes(settings, draft);
    let initial = service.content().unwrap_or_default();
    let on_ready: Box<dyn Fn(EditorHandle)> = {
        let service = Arc::clone(&service);
        Box::new(move |handle| {
            draft.editor.set(Some(handle));
            draft.load(&service);
        })
    };
    let on_event: Box<dyn Fn(EditorEvent)> = {
        let service = Arc::clone(&service);
        Box::new(move |event| {
            if matches!(event, EditorEvent::Edited { .. }) {
                draft.edited(&service);
            }
        })
    };
    let saving = Arc::clone(&service);
    let reverting = Arc::clone(&service);
    let savable = Signal::derive_local(move || {
        draft
            .problems
            .with(|problems| can_save(&draft.text.get(), &draft.saved.get(), problems))
    });
    let unchanged = Signal::derive_local(move || draft.text.get() == draft.saved.get());
    AnyView::new(view! {
        column(class = "sk-settings") {
            text(class = "sk-settings-path") {{move || draft.path.get()}}
            Editor(
                class = "sk-settings-editor",
                text = initial,
                language = "yaml",
                autofocus = false,
                a11y:label = tr(Text::SettingsEditor),
                on_ready = on_ready,
                on_event = on_event,
            )
            ProblemList()
            row(class = "sk-settings-actions") {
                Button(
                    disabled = Signal::derive_local(move || !savable.get()),
                    a11y:label = tr(Text::SettingsSave),
                    on:click = move |_| draft.save(&saving),
                ) {{tr(Text::SettingsSave)}}
                Button(
                    variant = ButtonVariant::Outline,
                    disabled = unchanged,
                    a11y:label = tr(Text::SettingsRevert),
                    on:click = move |_| draft.load(&reverting),
                ) {{tr(Text::SettingsRevert)}}
            }
            OpenFiles()
        }
    })
}

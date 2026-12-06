// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`OpenFiles`]: Open… another configuration by its path, or one of the recent files.

use std::path::{Path, PathBuf};

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::panel::Draft;
use super::settings_service;
use crate::i18n::{Text, current_language, tr, tr_with};

/// The name shown for a recent file: its file name and its folder.
fn shown_name(path: &Path) -> String {
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => format!("{name} — {}", folder.display()),
        _ => name,
    }
}

/// A field for the path of a file and its Open… button, then the recent files, each a button
/// that opens it; the file opened is loaded into the panel.
#[component]
#[must_use]
pub(super) fn OpenFiles() -> impl IntoView {
    let draft = Draft::current();
    let service = settings_service();
    let recent = RwSignal::new(
        service
            .as_ref()
            .map(|service| service.recent())
            .unwrap_or_default(),
    );
    let typed = RwSignal::new_local(String::new());
    let open = move |path: PathBuf| {
        if let Some(service) = &service {
            draft.open(service, &path);
            recent.set(service.recent());
        }
    };
    let open_typed = open.clone();
    let label = Text::SettingsOpenPath.render(current_language(), &[]);
    view! {
        column(class = "sk-settings-files") {
            row(class = "sk-settings-open") {
                Input(class = "sk-settings-open-path", value = typed, label = label.clone(), placeholder = label)
                Button(
                    variant = ButtonVariant::Outline,
                    a11y:label = tr(Text::SettingsOpen),
                    on:click = move |_| {
                        let path = typed.get_untracked();
                        if !path.trim().is_empty() {
                            open_typed(PathBuf::from(path.trim()));
                        }
                    },
                ) {{tr(Text::SettingsOpen)}}
            }
            text(class = "sk-settings-recent-title") {{tr(Text::SettingsRecent)}}
            for path in move || recent.get(), key = |path: &PathBuf| path.clone() {
                Button(
                    variant = ButtonVariant::Ghost,
                    a11y:label = tr_with(Text::SettingsOpenRecent, vec![("file", path.display().to_string())]),
                    on:click = {
                        let open = open.clone();
                        let path = path.clone();
                        move |_| open(path.clone())
                    },
                ) {{shown_name(&path)}}
            }
        }
    }
}

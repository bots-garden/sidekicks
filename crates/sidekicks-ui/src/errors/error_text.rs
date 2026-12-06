// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`ErrorText`]: an error in plain words — what went wrong, what to do, and the technical text
//! folded below.

use sidekicks_app::errors::{ErrorKind, Explanation};
use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::{action, message, style};
use crate::i18n::{Language, Text, language};

/// An error, shown while `error` holds one (Go: `chat/ErrorText.svelte`).
///
/// A known error (see `sidekicks_app::errors`) shows its message, then what to do, then
/// "Technical details", folded, with the error's own text. An error that is no known one shows
/// its text as it is. Everything follows the language of the interface.
///
/// For a screen reader it is named "Error: <message>"; it is an alert when `alert` is true (an
/// error that has just happened, which must be announced), a group otherwise (an error kept in
/// a history).
///
/// Props: `error`, the error to show (nothing is shown while it is `None`); `alert`, whether it
/// is announced as an alert.
#[component]
#[must_use]
pub fn ErrorText(error: Signal<Option<Explanation>>, alert: bool) -> impl IntoView {
    install_stylesheet(style::SHEET, style::CSS);
    view! {
        if move || error.with(Option::is_some) {
            {shown(error, alert)}
        }
    }
}

/// The error of `error`, its parts rebuilt when it or the language changes.
fn shown(error: Signal<Option<Explanation>>, alert: bool) -> AnyView {
    let in_force = language();
    let label = {
        let in_force = in_force.clone();
        move || {
            error.with(|error| {
                error.as_ref().map_or_else(String::new, |error| {
                    let language = in_force();
                    Text::ErrorLabel.render(language, &[("message", &message(error, language))])
                })
            })
        }
    };
    let body = move || match error.get() {
        Some(error) => AnyView::new(parts(&error, in_force())),
        None => AnyView::new(()),
    };
    let role = if alert { Role::Alert } else { Role::Group };
    AnyView::new(view! {
        column(class = "sk-error", a11y:role = role, a11y:label = label) {{body}}
    })
}

/// The message, the action and the folded details of `error`, in `language`.
fn parts(error: &Explanation, language: Language) -> Vec<AnyView> {
    let mut parts = vec![line("sk-error-message", message(error, language))];
    if let Some(action) = action(error, language) {
        parts.push(line("sk-error-action", action));
    }
    if error.kind() != ErrorKind::Unknown && !error.detail().is_empty() {
        parts.push(details(error.detail().to_owned(), language));
    }
    parts
}

/// A line of text with its class.
fn line(class: &'static str, said: String) -> AnyView {
    AnyView::new(view! { text(class = class) {{said}} })
}

/// The technical text, folded under "Technical details".
fn details(detail: String, language: Language) -> AnyView {
    let title = Text::ErrorDetails.render(language, &[]);
    AnyView::new(view! {
        Collapsible(class = "sk-error-details") {
            CollapsibleTrigger(a11y:label = title.clone()) {{title}}
            CollapsibleContent {
                text(class = "sk-error-detail") {{detail}}
            }
        }
    })
}

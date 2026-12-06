// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`StuckBanner`]: the agent goes in circles; offer to stop it.

use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui_ui::prelude::*;

use super::state::ConversationState;
use crate::i18n::{Text, language};

/// Shown, as an alert, while the answer being written ends with
/// [`STUCK_AFTER`](super::STUCK_AFTER) or more failed tool calls in a row; its button stops the
/// turn.
///
/// Props: `state`, the conversation; `on_stop`, what Stop does.
#[component]
#[must_use]
pub fn StuckBanner(state: ConversationState, on_stop: UnsyncCallback<()>) -> impl IntoView {
    view! {
        if move || state.stuck().is_some() {
            row(class = "sk-stuck", a11y:role = Role::Alert) {
                text(class = "sk-stuck-text") {{banner_text(state, Text::Stuck)}}
                Button(
                    variant = ButtonVariant::Destructive,
                    size = ButtonSize::Sm,
                    on:click = move |_| on_stop.run(()),
                ) {{banner_text(state, Text::StopAgent)}}
            }
        }
    }
}

/// `text` filled with the agent going in circles and its count of failures, following the
/// language.
fn banner_text(state: ConversationState, text: Text) -> impl Fn() -> String {
    let in_force = language();
    move || {
        state.stuck().map_or_else(String::new, |(agent, count)| {
            text.render(
                in_force(),
                &[("agent", &agent), ("count", &count.to_string())],
            )
        })
    }
}

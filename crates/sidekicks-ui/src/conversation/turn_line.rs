// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`turn_line`]: who is answering, and how many messages wait.

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::state::ConversationState;
use crate::i18n::{Text, language};

/// "alice is answering… · 2 waiting" with a spinner while a turn runs; nothing otherwise.
/// Announced as a status, so a screen reader says when an answer starts and ends.
///
#[must_use]
pub fn turn_line(state: ConversationState) -> impl IntoView {
    let in_force = language();
    let line = move || {
        let turn = state.turn();
        if !turn.busy {
            return String::new();
        }
        let agent = turn.answering.unwrap_or_default();
        let mut line = Text::TurnAnswering.render(in_force(), &[("agent", &agent)]);
        if turn.queued > 0 {
            let count = turn.queued.to_string();
            line.push_str(" · ");
            line.push_str(&Text::TurnWaiting.render(in_force(), &[("count", &count)]));
        }
        line
    };
    view! {
        row(class = "sk-turn-line", a11y:role = Role::Status) {
            if move || state.turn().busy {
                Spinner(a11y:hidden = true)
            }
            text {{line}}
        }
    }
}

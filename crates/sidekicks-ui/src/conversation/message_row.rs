// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`message_row`]: one message — its author, what it is doing, its parts, the permissions its
//! agent asked while writing it, how it ended.

use sidekicks_app::conversation::{Message, Role};
use sidekicks_app::errors::Explanation;
use zgui::prelude::*;

use super::model::{Activity, ending};
use super::part_view::PartViewProps;
use super::permission_card::permission_card;
use super::state::ConversationState;
use crate::errors::{ErrorTextProps, explain};
use crate::i18n::{Text, language};

/// One message of the conversation.
///
/// The author is "You" for the person, the agent's name otherwise; next to it, "waiting" for a
/// queued message, or what an answer is doing while it streams. The parts follow, keyed by
/// their position, then the cards of the permissions asked while it was written
/// ([`permission_card`]), then the line saying how the answer ended, when there is one to say,
/// and the error it ended with, in plain words ([`ErrorText`](crate::errors::ErrorText)).
///
/// `message` is updated in place as it streams; `state` is the conversation it belongs to.
#[must_use]
pub fn message_row(state: ConversationState, message: RwSignal<Message>) -> impl IntoView {
    let (role, agent, id) =
        message.with_untracked(|message| (message.role, message.agent.clone(), message.id.clone()));
    let in_force = language();
    let author = {
        let in_force = in_force.clone();
        move || match role {
            Role::User => Text::MessageYou.render(in_force(), &[]),
            Role::Agent | Role::System => agent.clone(),
        }
    };
    let note = {
        let in_force = in_force.clone();
        move || {
            message.with(|message| {
                if message.queued {
                    Text::MessageQueued.render(in_force(), &[])
                } else {
                    Activity::of(message)
                        .map(|activity| activity.text().render(in_force(), &[]))
                        .unwrap_or_default()
                }
            })
        }
    };
    let ending = move || {
        message
            .with(ending)
            .map_or_else(String::new, |text| text.render(in_force(), &[]))
    };
    let error = Signal::derive(move || message.with(failure));
    view! {
        column(class = "sk-message", attr:data-role = role_name(role)) {
            row(class = "sk-message-author") {
                text(class = "sk-message-name") {{author}}
                text(class = "sk-message-note") {{note}}
            }
            for index in move || part_indices(message), key = |index: &usize| *index {
                PartView(message = message, index = index)
            }
            for asked in move || state.permission_ids(Some(&id)), key = |asked: &String| asked.clone() {
                {permission_card(state, asked)}
            }
            text(class = "sk-message-ending") {{ending}}
            ErrorText(error = error, alert = false)
        }
    }
}

/// The error a finished answer ended with, explained.
fn failure(message: &Message) -> Option<Explanation> {
    message
        .error
        .as_deref()
        .filter(|_| message.done)
        .map(explain)
}

/// The value of `data-role`, which the style sheet selects on.
fn role_name(role: Role) -> &'static str {
    match role {
        Role::User => "user",
        Role::Agent => "agent",
        Role::System => "system",
    }
}

/// The positions of the parts of `message` (tracked).
fn part_indices(message: RwSignal<Message>) -> Vec<usize> {
    (0..message.with(|message| message.parts.len())).collect()
}

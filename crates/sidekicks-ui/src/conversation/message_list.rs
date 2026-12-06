// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`MessageList`]: the scrolling list of the messages, which follows the answer being written.

use zgui::prelude::*;
use zgui::reactive::{LocalStorage, RenderEffect, StoredValue};
use zgui_ui::prelude::*;

use super::follow::Follow;
use super::message_row::message_row;
use super::permission_card::permission_card;
use super::state::ConversationState;
use crate::i18n::{Text, tr, tr_with};

/// The messages, in a scroll area.
///
/// Props: `state`, the conversation; `agent`, the agent named by the empty conversation's text.
#[component]
#[must_use]
pub fn MessageList(state: ConversationState, agent: String) -> impl IntoView {
    view! {
        ScrollArea(class = "sk-messages", a11y:label = tr(Text::ConversationMessages)) {
            MessageColumn(state = state, agent = agent)
        }
    }
}

/// The column inside the scroll area: the messages keyed by id, the permission cards that go
/// under no message, and an end marker brought into view after each change while the reader is
/// at the bottom ([`Follow`]).
///
/// Props: as [`MessageList`].
#[component]
#[must_use]
pub fn MessageColumn(state: ConversationState, agent: String) -> impl IntoView {
    let end = NodeRef::new();
    let follow = StoredValue::new_local(Follow::default());
    follow_the_reader(follow);
    let scroll = RenderEffect::new(move |_| {
        state.track_changes();
        if follow.with_value(Follow::following) {
            end.scroll_to(ScrollTarget::IntoViewEnd, ScrollBehavior::Instant);
        }
    });
    on_cleanup_local(move || drop(scroll));
    let empty = tr_with(Text::ConversationEmpty, vec![("agent", agent)]);
    view! {
        column(class = "sk-message-list") {
            if move || state.is_empty() {
                text(class = "sk-conversation-empty") {{empty.clone()}}
            }
            for id in move || state.ids(), key = |id: &String| id.clone() {
                {message_row(state, state.message(&id))}
            }
            for asked in move || state.permission_ids(None), key = |asked: &String| asked.clone() {
                {permission_card(state, asked)}
            }
            box(node_ref = end, class = "sk-messages-end")
        }
    }
}

/// Feeds `follow` with every position of the enclosing scroll area.
fn follow_the_reader(follow: StoredValue<Follow, LocalStorage>) {
    let Some(area) = ScrollAreaContext::current() else {
        return;
    };
    let watch = RenderEffect::new(move |_| {
        let position = area.position();
        follow.update_value(|follow| {
            follow.observe(
                position.offset.y.0,
                position.content_size.height.0,
                position.scrollport.height.0,
            );
        });
    });
    on_cleanup_local(move || drop(watch));
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`ConversationView`]: the centre of the window when a conversation is open.

use std::rc::Rc;

use sidekicks_app::conversation::{ChannelEvent, Conversations};
use sidekicks_app::events::EventReceiver;
use sidekicks_app::links::{LinkTarget, open_in_browser};
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;

use super::composer::{ComposerActions, ComposerProps};
use super::message_list::MessageListProps;
use super::part_view::LinkHandler;
use super::permission_card::PermissionActions;
use super::state::ConversationState;
use super::stuck_banner::StuckBannerProps;
use super::style::CONVERSATION_CSS;
use super::turn_line::turn_line;
use super::usage_gauge::UsageGaugeProps;
use crate::bridge::drain_events;
use crate::i18n::{Text, current_language};

/// A conversation: its messages (following the answer being written) with the permission cards
/// of its agent (answered through `service`, one answer each), the stuck-agent banner,
/// the turn line with the context usage gauge, and the message box.
///
/// What the person does goes to `service`; what happens comes back through `events`, drained
/// once per frame ([`drain_events`]): a stream at any rate is one update of the view per frame.
///
/// Props: `channel`, the channel shown; `agent`, the agent it talks to (named by the empty
/// conversation and the message box); `service`, the conversation services; `events`, the
/// channel events of the bus, which this view owns from now on.
///
/// ```no_run
/// use std::rc::Rc;
/// use std::sync::Arc;
/// use sidekicks_app::conversation::{ChannelEvent, ScriptedConversations};
/// use sidekicks_app::events::channel;
/// use sidekicks_ui::conversation::ConversationViewProps;
/// use zgui::prelude::*;
///
/// let (emitter, receiver) = channel::<ChannelEvent>();
/// let service = ScriptedConversations::new("alice", Arc::new(emitter), |_turn| {});
/// let view = view! {
///     ConversationView(channel = "general".to_owned(), agent = "alice".to_owned(),
///         service = Rc::new(service), events = receiver)
/// };
/// ```
#[component]
#[must_use]
pub fn ConversationView(
    channel: String,
    agent: String,
    service: Rc<dyn Conversations>,
    events: EventReceiver<ChannelEvent>,
) -> impl IntoView {
    install_stylesheet("sk-conversation", CONVERSATION_CSS);
    LinkHandler::provide(UnsyncCallback::new(|href: String| follow_link(&href)));
    let state = ConversationState::new(&channel);
    drain_events(events, move |batch| state.apply(batch));
    state.add_waiting(service.permissions(&channel));
    let prompts = service.prompts(&channel);
    let on_answer = {
        let service = Rc::clone(&service);
        UnsyncCallback::new(move |(id, option): (String, String)| {
            // Refused when the request no longer waits (already answered, or Stop came first):
            // its card already says how it ended.
            let _ = service.answer_permission(&id, &option);
        })
    };
    let on_send = {
        let (service, channel) = (Rc::clone(&service), channel.clone());
        UnsyncCallback::new(move |text: String| service.send(&channel, &text))
    };
    let on_stop = UnsyncCallback::new(move |()| service.stop(&channel));
    PermissionActions { on_answer, on_stop }.provide();
    let actions = ComposerActions { on_send, on_stop };
    let busy = Signal::derive(move || state.turn().busy);
    let placeholder = Text::ComposerPlaceholder.render(current_language(), &[("agent", &agent)]);
    view! {
        column(class = "sk-conversation") {
            MessageList(state = state, agent = agent.clone())
            StuckBanner(state = state, on_stop = on_stop)
            row(class = "sk-turn") {
                box(class = "sk-turn-main") {{turn_line(state)}}
                UsageGauge(state = state, agent = agent)
            }
            Composer(placeholder = placeholder, prompts = prompts, busy = busy, actions = actions)
        }
    }
}

/// A link of an answer: a site opens in the system browser; a file of the agent will open beside
/// the conversation (#81), and does nothing until then.
fn follow_link(href: &str) {
    if let LinkTarget::Site(url) = LinkTarget::of(href) {
        // A browser that cannot be started is not worth interrupting the conversation for.
        let _ = open_in_browser(&url);
    }
}

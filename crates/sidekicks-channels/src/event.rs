// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The channel events that carry messages, turns, usage and permission requests:
//! `message:updated`, `message:delta`, `turn:changed`, `usage:changed`, `permission:requested`,
//! `permission:resolved` (ADR 0008, decision 5).
//!
//! They live here, with the message types, rather than in `sidekicks-events`, which knows no
//! channel type. The application wraps [`ChannelEvent`] next to `CoreEvent` in its own event
//! type. `channels:changed` joins this enum with the channels (#68).
//!
//! Go reference: `internal/channels/channels.go` (`MessagePayload`, `DeltaPayload`,
//! `UsagePayload`, `Permission`, `PermissionResolvedPayload`).

use sidekicks_acp::Usage;
use sidekicks_events::{Coalesce, EventName, Named};

use crate::message::{Message, Part, PartKind};
use crate::permission::{Permission, PermissionResolved};

/// How a [`MessageDelta`] changes its part.
///
/// ```
/// use sidekicks_channels::{Change, Part};
///
/// let fragment = Change::Append("Hello".into());
/// let whole = Change::Replace(Part::Plan(Vec::new()));
/// assert_ne!(fragment, whole);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// Text appended to a text or thought part (the part starts when the index is the next one).
    Append(String),
    /// The whole part, which replaces the one at the index (or is added as the next one).
    Replace(Part),
}

/// A part of a streaming message changed (`message:delta`).
///
/// ```
/// use sidekicks_channels::{Change, MessageDelta, PartKind};
///
/// let delta = MessageDelta {
///     channel: "general".into(),
///     message: "m1".into(),
///     index: 0,
///     kind: PartKind::Text,
///     change: Change::Append("Hello".into()),
/// };
/// assert_eq!(delta.index, 0);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageDelta {
    /// The channel of the message.
    pub channel: String,
    /// The message's id.
    pub message: String,
    /// The index of the part in the message.
    pub index: usize,
    /// What the part holds.
    pub kind: PartKind,
    /// The change.
    pub change: Change,
}

impl MessageDelta {
    /// Whether `next` changes the same part of the same message.
    fn same_part(&self, next: &MessageDelta) -> bool {
        self.index == next.index
            && self.kind == next.kind
            && self.message == next.message
            && self.channel == next.channel
    }
}

/// The context window use of an agent in a channel changed (`usage:changed`).
///
/// ```
/// use sidekicks_acp::Usage;
/// use sidekicks_channels::UsageChanged;
///
/// let changed = UsageChanged {
///     channel: "general".into(),
///     agent: "alice".into(),
///     usage: Usage { used: 53_000, size: 200_000 },
/// };
/// assert_eq!(changed.usage.percent(), Some(26));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageChanged {
    /// The channel, whose session with the agent this is.
    pub channel: String,
    /// The agent.
    pub agent: String,
    /// Its use now.
    pub usage: Usage,
}

/// A channel started or stopped answering, or the queue of its waiting messages changed
/// (`turn:changed`).
///
/// ```
/// use sidekicks_channels::TurnChanged;
///
/// let idle = TurnChanged::idle("general");
/// assert!(!idle.busy && idle.answering.is_none() && idle.queued == 0);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TurnChanged {
    /// The channel.
    pub channel: String,
    /// Whether an answer is being written (one turn at a time, ADR 0008, decision 3).
    pub busy: bool,
    /// The agent answering, when one is.
    pub answering: Option<String>,
    /// How many messages of the person wait for the turn to end.
    pub queued: usize,
}

impl TurnChanged {
    /// A channel where nobody answers and nothing waits.
    pub fn idle(channel: impl Into<String>) -> Self {
        Self {
            channel: channel.into(),
            busy: false,
            answering: None,
            queued: 0,
        }
    }
}

/// The events of the channels that carry their own types.
///
/// ```
/// use sidekicks_channels::{ChannelEvent, Message, Role};
/// use sidekicks_events::{EventName, Named};
///
/// let event = ChannelEvent::MessageUpdated(Message::new("m1", "general", Role::User, ""));
/// assert_eq!(event.name(), EventName::MessageUpdated);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChannelEvent {
    /// `message:updated`: a message was added, or finished; it carries the whole message.
    MessageUpdated(Message),
    /// `message:delta`: a part of a streaming message changed.
    MessageDelta(MessageDelta),
    /// `turn:changed`: the channel's turn state, whole.
    TurnChanged(TurnChanged),
    /// `usage:changed`
    UsageChanged(UsageChanged),
    /// `permission:requested`: an agent asks whether it may run a tool call.
    PermissionRequested(Permission),
    /// `permission:resolved`: a request was answered or cancelled.
    PermissionResolved(PermissionResolved),
}

impl Named for ChannelEvent {
    fn name(&self) -> EventName {
        match self {
            ChannelEvent::MessageUpdated(_) => EventName::MessageUpdated,
            ChannelEvent::MessageDelta(_) => EventName::MessageDelta,
            ChannelEvent::TurnChanged(_) => EventName::TurnChanged,
            ChannelEvent::UsageChanged(_) => EventName::UsageChanged,
            ChannelEvent::PermissionRequested(_) => EventName::PermissionRequested,
            ChannelEvent::PermissionResolved(_) => EventName::PermissionResolved,
        }
    }
}

/// What merges, and why:
///
/// - deltas of the same part of the same message: appended text is appended (a stream at 500
///   fragments a second becomes one change per frame), and a replaced part wins over what came
///   before it, to which text appended afterwards is added;
/// - two whole versions of the same message: the last one wins;
/// - two usages of the same agent in the same channel: the last one wins;
/// - two turn states of the same channel: the last one wins.
/// - permission events never merge: each request is a card, each answer closes one.
///
/// A delta never merges into a whole message or the other way round: only adjacent events
/// merge, so a finished message never overtakes its last fragments.
///
/// ```
/// use sidekicks_channels::{Change, ChannelEvent, MessageDelta, PartKind};
/// use sidekicks_events::coalesce;
///
/// let fragment = |text: &str| ChannelEvent::MessageDelta(MessageDelta {
///     channel: "general".into(), message: "m1".into(), index: 0,
///     kind: PartKind::Text, change: Change::Append(text.into()),
/// });
/// assert_eq!(coalesce(vec![fragment("Hel"), fragment("lo")]), [fragment("Hello")]);
/// ```
impl Coalesce for ChannelEvent {
    fn absorb(&mut self, next: Self) -> Result<(), Self> {
        match (self, next) {
            (ChannelEvent::MessageDelta(current), ChannelEvent::MessageDelta(next))
                if current.same_part(&next) =>
            {
                merge_change(&mut current.change, next.change).map_err(|text| {
                    ChannelEvent::MessageDelta(MessageDelta {
                        change: Change::Append(text),
                        ..next
                    })
                })
            }
            (ChannelEvent::MessageUpdated(current), ChannelEvent::MessageUpdated(next))
                if current.id == next.id && current.channel == next.channel =>
            {
                *current = next;
                Ok(())
            }
            (ChannelEvent::UsageChanged(current), ChannelEvent::UsageChanged(next))
                if current.agent == next.agent && current.channel == next.channel =>
            {
                *current = next;
                Ok(())
            }
            (ChannelEvent::TurnChanged(current), ChannelEvent::TurnChanged(next))
                if current.channel == next.channel =>
            {
                *current = next;
                Ok(())
            }
            (_, next) => Err(next),
        }
    }
}

/// Merges `next` into `current`, two changes of the same part, or gives back the text of
/// `next` when it is a fragment that cannot follow `current` (the only change refused).
fn merge_change(current: &mut Change, next: Change) -> Result<(), String> {
    match next {
        Change::Replace(_) => {
            *current = next;
            Ok(())
        }
        Change::Append(more) => match current {
            Change::Append(text) => {
                text.push_str(&more);
                Ok(())
            }
            Change::Replace(part) => {
                if part.append(&more) {
                    Ok(())
                } else {
                    Err(more)
                }
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::message::Role;
    use sidekicks_acp::ToolCall;
    use sidekicks_events::coalesce;

    fn delta(message: &str, index: usize, kind: PartKind, change: Change) -> ChannelEvent {
        ChannelEvent::MessageDelta(MessageDelta {
            channel: "general".into(),
            message: message.into(),
            index,
            kind,
            change,
        })
    }

    fn text(index: usize, fragment: &str) -> ChannelEvent {
        delta("m1", index, PartKind::Text, Change::Append(fragment.into()))
    }

    fn tool(title: &str) -> ChannelEvent {
        delta(
            "m1",
            1,
            PartKind::Tool,
            Change::Replace(Part::Tool(ToolCall::new("t1", title))),
        )
    }

    fn usage(agent: &str, used: u64) -> ChannelEvent {
        ChannelEvent::UsageChanged(UsageChanged {
            channel: "general".into(),
            agent: agent.into(),
            usage: Usage { used, size: 100 },
        })
    }

    fn whole(id: &str, done: bool) -> ChannelEvent {
        let mut message = Message::new(id, "general", Role::Agent, "alice");
        message.done = done;
        ChannelEvent::MessageUpdated(message)
    }

    #[test]
    fn fragments_of_one_part_are_appended_in_order() {
        let merged = coalesce(vec![text(0, "a"), text(0, "b"), text(0, "c")]);
        assert_eq!(merged, [text(0, "abc")]);
    }

    #[test]
    fn fragments_of_two_parts_or_two_messages_stay_apart() {
        let other = delta("m2", 0, PartKind::Text, Change::Append("x".into()));
        let thought = delta("m1", 0, PartKind::Thought, Change::Append("y".into()));
        let events = vec![text(0, "a"), text(1, "b"), other, thought];
        assert_eq!(coalesce(events.clone()), events);
    }

    #[test]
    fn a_replaced_part_wins() {
        assert_eq!(coalesce(vec![tool("ls"), tool("ls -la")]), [tool("ls -la")]);
    }

    #[test]
    fn a_fragment_after_a_replaced_text_part_is_added_to_it() {
        let replaced = delta(
            "m1",
            0,
            PartKind::Text,
            Change::Replace(Part::Text("Hello ".into())),
        );
        let merged = coalesce(vec![replaced, text(0, "world")]);
        assert_eq!(
            merged,
            [delta(
                "m1",
                0,
                PartKind::Text,
                Change::Replace(Part::Text("Hello world".into()))
            )]
        );
    }

    #[test]
    fn a_finished_message_never_absorbs_its_fragments() {
        let events = vec![text(0, "a"), whole("m1", true)];
        assert_eq!(coalesce(events.clone()), events);
        let events = vec![whole("m1", false), text(0, "a")];
        assert_eq!(coalesce(events.clone()), events);
    }

    #[test]
    fn the_last_version_of_a_message_wins() {
        let merged = coalesce(vec![
            whole("m1", false),
            whole("m1", true),
            whole("m2", false),
        ]);
        assert_eq!(merged, [whole("m1", true), whole("m2", false)]);
    }

    #[test]
    fn the_last_usage_of_an_agent_wins() {
        let merged = coalesce(vec![usage("alice", 1), usage("alice", 2), usage("bob", 3)]);
        assert_eq!(merged, [usage("alice", 2), usage("bob", 3)]);
    }

    fn requested(id: &str) -> ChannelEvent {
        ChannelEvent::PermissionRequested(crate::permission::Permission {
            id: id.into(),
            channel: "general".into(),
            agent: "alice".into(),
            message: None,
            request: sidekicks_acp::PermissionRequest::new(
                sidekicks_acp::SessionId("s1".into()),
                "t1",
            ),
            rejections: 0,
        })
    }

    fn resolved(id: &str) -> ChannelEvent {
        ChannelEvent::PermissionResolved(PermissionResolved {
            id: id.into(),
            channel: "general".into(),
            agent: "alice".into(),
            outcome: crate::permission::Outcome::Cancelled,
            rejections: 0,
        })
    }

    fn turn(channel: &str, queued: usize) -> ChannelEvent {
        ChannelEvent::TurnChanged(TurnChanged {
            queued,
            ..TurnChanged::idle(channel)
        })
    }

    #[test]
    fn permission_events_never_merge() {
        let events = vec![
            requested("p-1"),
            requested("p-1"),
            resolved("p-1"),
            resolved("p-1"),
        ];
        assert_eq!(coalesce(events.clone()), events);
    }

    #[test]
    fn the_last_turn_state_of_a_channel_wins() {
        let merged = coalesce(vec![turn("a", 1), turn("a", 2), turn("b", 3)]);
        assert_eq!(merged, [turn("a", 2), turn("b", 3)]);
    }

    #[test]
    fn every_channel_event_has_its_catalogue_name() {
        for (event, name) in [
            (whole("m1", true), "message:updated"),
            (text(0, "a"), "message:delta"),
            (turn("general", 0), "turn:changed"),
            (usage("alice", 1), "usage:changed"),
            (requested("p-1"), "permission:requested"),
            (resolved("p-1"), "permission:resolved"),
        ] {
            assert_eq!(event.name().as_str(), name);
        }
    }

    #[test]
    fn merged_deltas_rebuild_the_same_message() {
        use sidekicks_acp::Update;
        let mut domain = Message::new("m1", "general", Role::Agent, "alice");
        let mut events = Vec::new();
        for update in [
            Update::Message("Hel".into()),
            Update::Message("lo".into()),
            Update::ToolCall(ToolCall::new("t1", "ls")),
            Update::ToolCall(ToolCall::new("t2", "cat")),
            Update::Message(" world".into()),
            Update::Message("!".into()),
        ] {
            events.extend(domain.apply(&update).map(ChannelEvent::MessageDelta));
        }
        let merged = coalesce(events);
        assert_eq!(merged.len(), 4);
        let mut shown = Message::new("m1", "general", Role::Agent, "alice");
        for event in &merged {
            let ChannelEvent::MessageDelta(delta) = event else {
                panic!("{event:?}")
            };
            assert!(shown.apply_delta(delta));
        }
        assert_eq!(shown, domain);
    }
}

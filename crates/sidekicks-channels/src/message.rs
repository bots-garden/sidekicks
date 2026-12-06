// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The messages of a channel and their parts (ADR 0008, decision 4).
//!
//! Only what a streaming answer needs is here: routing, the queue, attachments and the store
//! come with the channels themselves (#68).
//!
//! Go reference: `internal/channels/channels.go` (`Part`, `Message`) and the session handler of
//! `internal/channels/turns.go`.

use sidekicks_acp::{PlanEntry, StopReason, ToolCall, Update};

use crate::event::{Change, MessageDelta};

/// Who wrote a message.
///
/// ```
/// use sidekicks_channels::Role;
///
/// assert_ne!(Role::User, Role::Agent);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// The person using Sidekicks.
    User,
    /// An agent, named by [`Message::agent`].
    Agent,
    /// Sidekicks itself (an agent joined, a turn failed…).
    System,
}

/// What a part holds, without its content.
///
/// ```
/// use sidekicks_channels::{Part, PartKind};
///
/// assert_eq!(Part::Thought("hmm".into()).kind(), PartKind::Thought);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PartKind {
    /// Markdown text of the answer.
    Text,
    /// The agent's reasoning, shown folded.
    Thought,
    /// A tool call.
    Tool,
    /// The agent's plan.
    Plan,
}

/// A piece of a message. While a message streams, text and thought parts grow by fragments and
/// tool and plan parts are replaced whole.
///
/// ```
/// use sidekicks_channels::{Part, PartKind};
///
/// let part = Part::Text("Hello".into());
/// assert_eq!((part.kind(), part.text()), (PartKind::Text, Some("Hello")));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// Markdown text of the answer.
    Text(String),
    /// The agent's reasoning.
    Thought(String),
    /// A tool call, as last described by the agent.
    Tool(ToolCall),
    /// The agent's plan, as last sent.
    Plan(Vec<PlanEntry>),
}

impl Part {
    /// What this part holds.
    ///
    /// ```
    /// use sidekicks_channels::{Part, PartKind};
    ///
    /// assert_eq!(Part::Plan(Vec::new()).kind(), PartKind::Plan);
    /// ```
    #[must_use]
    pub fn kind(&self) -> PartKind {
        match self {
            Part::Text(_) => PartKind::Text,
            Part::Thought(_) => PartKind::Thought,
            Part::Tool(_) => PartKind::Tool,
            Part::Plan(_) => PartKind::Plan,
        }
    }

    /// The text of a text or thought part; `None` for the others.
    ///
    /// ```
    /// use sidekicks_channels::Part;
    ///
    /// assert_eq!(Part::Thought("hmm".into()).text(), Some("hmm"));
    /// assert_eq!(Part::Plan(Vec::new()).text(), None);
    /// ```
    #[must_use]
    pub fn text(&self) -> Option<&str> {
        match self {
            Part::Text(text) | Part::Thought(text) => Some(text),
            Part::Tool(_) | Part::Plan(_) => None,
        }
    }

    /// Appends `fragment` to a text or thought part; returns `false`, changing nothing, for the
    /// others.
    ///
    /// ```
    /// use sidekicks_channels::Part;
    ///
    /// let mut part = Part::Text("Hello ".into());
    /// assert!(part.append("world"));
    /// assert_eq!(part.text(), Some("Hello world"));
    /// ```
    pub fn append(&mut self, fragment: &str) -> bool {
        match self {
            Part::Text(text) | Part::Thought(text) => {
                text.push_str(fragment);
                true
            }
            Part::Tool(_) | Part::Plan(_) => false,
        }
    }

    /// An empty text or thought part of `kind`; `None` for the other kinds.
    fn empty(kind: PartKind) -> Option<Part> {
        match kind {
            PartKind::Text => Some(Part::Text(String::new())),
            PartKind::Thought => Some(Part::Thought(String::new())),
            PartKind::Tool | PartKind::Plan => None,
        }
    }
}

/// One message of a channel.
///
/// An agent's answer starts empty and not done; [`Message::apply`] adds what the agent streams
/// and gives the [`MessageDelta`] to send to the interface, which keeps its own copy up to date
/// with [`Message::apply_delta`].
///
/// ```
/// use sidekicks_acp::Update;
/// use sidekicks_channels::{Message, Part, Role};
///
/// let mut answer = Message::new("m1", "general", Role::Agent, "alice");
/// answer.apply(&Update::Message("Hello ".into()));
/// answer.apply(&Update::Message("world".into()));
/// assert_eq!(answer.parts, [Part::Text("Hello world".into())]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    /// Its id, unique in the channel.
    pub id: String,
    /// The channel it belongs to.
    pub channel: String,
    /// The author of an agent message, or the agent a system message is about; empty otherwise.
    pub agent: String,
    /// Who wrote it.
    pub role: Role,
    /// Its parts, in order.
    pub parts: Vec<Part>,
    /// `false` while an agent's answer streams.
    pub done: bool,
    /// A message of the person waiting for the answer being written to end (ADR 0008,
    /// decision 3); it is sent when the turn ends.
    pub queued: bool,
    /// Why an agent's answer ended, once it has. On a message of the person,
    /// [`StopReason::Cancelled`] means it was never sent: Stop dropped it from the queue.
    pub stop_reason: Option<StopReason>,
    /// Why an agent's answer ended without a stop reason, to show as is.
    pub error: Option<String>,
}

impl Message {
    /// An empty message, not done.
    ///
    /// ```
    /// use sidekicks_channels::{Message, Role};
    ///
    /// let message = Message::new("m1", "general", Role::User, "");
    /// assert!(message.parts.is_empty() && !message.done);
    /// ```
    pub fn new(
        id: impl Into<String>,
        channel: impl Into<String>,
        role: Role,
        agent: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            channel: channel.into(),
            agent: agent.into(),
            role,
            parts: Vec::new(),
            done: false,
            queued: false,
            stop_reason: None,
            error: None,
        }
    }

    /// Adds what the agent reported to this message and returns the change to send to the
    /// interface; `None` for the updates that are not part of a message (usage, commands).
    ///
    /// A text or thought fragment is appended to the last part when it is of the same kind, else
    /// starts a new part. A tool call adds a part; its updates change that part (or add one when
    /// the call was never announced). A plan replaces the message's plan part.
    ///
    /// ```
    /// use sidekicks_acp::{ToolCall, Update};
    /// use sidekicks_channels::{Change, Message, Role};
    ///
    /// let mut answer = Message::new("m1", "general", Role::Agent, "alice");
    /// answer.apply(&Update::Thought("Let me look.".into()));
    /// let delta = answer.apply(&Update::ToolCall(ToolCall::new("t1", "bash: ls"))).unwrap();
    /// assert_eq!(delta.index, 1);
    /// assert!(matches!(delta.change, Change::Replace(_)));
    /// ```
    pub fn apply(&mut self, update: &Update) -> Option<MessageDelta> {
        let (index, change) = match update {
            Update::Message(text) => self.append(PartKind::Text, text),
            Update::Thought(text) => self.append(PartKind::Thought, text),
            Update::ToolCall(call) => self.put(Part::Tool(call.clone()), None),
            Update::ToolCallUpdate(change) => {
                let index = self.tool_index(&change.id);
                let mut call = index
                    .and_then(|index| match &self.parts[index] {
                        Part::Tool(call) => Some(call.clone()),
                        _ => None,
                    })
                    .unwrap_or_else(|| ToolCall::from(change.clone()));
                call.apply(change);
                self.put(Part::Tool(call), index)
            }
            Update::Plan(entries) => {
                let index = self
                    .parts
                    .iter()
                    .rposition(|part| part.kind() == PartKind::Plan);
                self.put(Part::Plan(entries.clone()), index)
            }
            Update::Usage(_) | Update::Commands(_) => return None,
        };
        Some(MessageDelta {
            channel: self.channel.clone(),
            message: self.id.clone(),
            index,
            kind: self.parts[index].kind(),
            change,
        })
    }

    /// Applies a change made by [`Message::apply`] to a copy of the message, as the interface
    /// does; returns `false`, changing nothing, when the delta is for another message or does not
    /// fit (a fragment for a tool part, an index beyond the next part).
    ///
    /// ```
    /// use sidekicks_acp::Update;
    /// use sidekicks_channels::{Message, Role};
    ///
    /// let mut domain = Message::new("m1", "general", Role::Agent, "alice");
    /// let mut shown = domain.clone();
    /// let delta = domain.apply(&Update::Message("Hi".into())).unwrap();
    /// assert!(shown.apply_delta(&delta));
    /// assert_eq!(shown, domain);
    /// ```
    pub fn apply_delta(&mut self, delta: &MessageDelta) -> bool {
        if delta.channel != self.channel || delta.message != self.id {
            return false;
        }
        if delta.index == self.parts.len() {
            let Some(part) = (match &delta.change {
                Change::Append(_) => Part::empty(delta.kind),
                Change::Replace(part) => Some(part.clone()),
            }) else {
                return false;
            };
            self.parts.push(part);
            if matches!(delta.change, Change::Replace(_)) {
                return true;
            }
        }
        match (self.parts.get_mut(delta.index), &delta.change) {
            (Some(part), Change::Append(text)) if part.kind() == delta.kind => part.append(text),
            (Some(part), Change::Replace(replacement)) => {
                part.clone_from(replacement);
                true
            }
            _ => false,
        }
    }

    /// Appends `text` to the last part when it is of `kind`, else to a new part.
    fn append(&mut self, kind: PartKind, text: &str) -> (usize, Change) {
        let last = self.parts.last_mut().filter(|part| part.kind() == kind);
        match last {
            Some(part) => {
                part.append(text);
            }
            None => self.parts.extend(Part::empty(kind).map(|mut part| {
                part.append(text);
                part
            })),
        }
        (self.parts.len() - 1, Change::Append(text.to_owned()))
    }

    /// Puts `part` at `index`, or at the end (in a placeholder it then overwrites) when `index`
    /// is `None`.
    fn put(&mut self, part: Part, index: Option<usize>) -> (usize, Change) {
        let index = index.unwrap_or_else(|| {
            self.parts.push(Part::Plan(Vec::new()));
            self.parts.len() - 1
        });
        self.parts[index].clone_from(&part);
        (index, Change::Replace(part))
    }

    /// The index of the part of tool call `id`.
    fn tool_index(&self, id: &str) -> Option<usize> {
        self.parts
            .iter()
            .position(|part| matches!(part, Part::Tool(call) if call.id == id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sidekicks_acp::{Diff, PlanPriority, PlanStatus, ToolCallUpdate, ToolStatus, Usage};

    fn answer() -> Message {
        Message::new("m1", "general", Role::Agent, "alice")
    }

    fn step(status: PlanStatus) -> Vec<PlanEntry> {
        vec![PlanEntry {
            content: "List the files".into(),
            priority: PlanPriority::High,
            status,
        }]
    }

    #[test]
    fn fragments_of_one_kind_grow_one_part_and_a_new_kind_starts_another() {
        let mut message = answer();
        for update in [
            Update::Thought("Let me ".into()),
            Update::Thought("look.".into()),
            Update::Message("Hello ".into()),
            Update::Message("world".into()),
        ] {
            message.apply(&update);
        }
        assert_eq!(
            message.parts,
            [
                Part::Thought("Let me look.".into()),
                Part::Text("Hello world".into())
            ]
        );
    }

    #[test]
    fn a_tool_call_update_changes_its_part_in_place() {
        let mut message = answer();
        message.apply(&Update::ToolCall(ToolCall::new("t1", "bash: ls")));
        message.apply(&Update::Message("done".into()));
        let delta = message
            .apply(&Update::ToolCallUpdate(ToolCallUpdate {
                status: Some(ToolStatus::Completed),
                ..ToolCallUpdate::new("t1")
            }))
            .unwrap();
        assert_eq!(delta.index, 0);
        assert_eq!(
            message.parts[0],
            Part::Tool(ToolCall {
                status: ToolStatus::Completed,
                ..ToolCall::new("t1", "bash: ls")
            })
        );
    }

    #[test]
    fn a_tool_call_keeps_its_diffs_until_an_update_replaces_them() {
        let mut message = answer();
        let diff = Diff::new("notes.md", Some("a"), "b");
        message.apply(&Update::ToolCall(ToolCall {
            input: Some("notes.md".into()),
            diffs: vec![diff.clone()],
            ..ToolCall::new("t1", "Edit notes.md")
        }));
        message.apply(&Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::InProgress),
            output: Some("first".into()),
            ..ToolCallUpdate::new("t1")
        }));
        let delta = message
            .apply(&Update::ToolCallUpdate(ToolCallUpdate {
                status: Some(ToolStatus::Completed),
                output: Some("first\nsecond".into()),
                ..ToolCallUpdate::new("t1")
            }))
            .unwrap();
        assert_eq!(delta.index, 0, "the same part, changed in place");
        let Part::Tool(call) = &message.parts[0] else {
            panic!("a tool part");
        };
        assert_eq!(call.input.as_deref(), Some("notes.md"));
        assert_eq!(call.output, "first\nsecond");
        assert_eq!(call.diffs, [diff]);
        message.apply(&Update::ToolCallUpdate(ToolCallUpdate {
            diffs: Some(Vec::new()),
            ..ToolCallUpdate::new("t1")
        }));
        assert!(matches!(&message.parts[0], Part::Tool(call) if call.diffs.is_empty()));
    }

    #[test]
    fn an_update_of_an_unknown_tool_call_adds_its_part() {
        let mut message = answer();
        message.apply(&Update::ToolCallUpdate(ToolCallUpdate {
            title: Some("read".into()),
            ..ToolCallUpdate::new("t9")
        }));
        assert_eq!(message.parts, [Part::Tool(ToolCall::new("t9", "read"))]);
    }

    #[test]
    fn a_new_plan_replaces_the_plan_part() {
        let mut message = answer();
        message.apply(&Update::Plan(step(PlanStatus::InProgress)));
        message.apply(&Update::Message("working".into()));
        let delta = message
            .apply(&Update::Plan(step(PlanStatus::Completed)))
            .unwrap();
        assert_eq!(delta.index, 0);
        assert_eq!(message.parts.len(), 2);
        assert_eq!(message.parts[0], Part::Plan(step(PlanStatus::Completed)));
    }

    #[test]
    fn usage_and_commands_are_not_parts_of_a_message() {
        let mut message = answer();
        assert_eq!(message.apply(&Update::Usage(Usage::default())), None);
        assert_eq!(message.apply(&Update::Commands(Vec::new())), None);
        assert_eq!(message.parts, []);
    }

    #[test]
    fn the_interface_copy_follows_the_domain_through_deltas() {
        let mut domain = answer();
        let mut shown = answer();
        for update in [
            Update::Thought("hmm".into()),
            Update::Plan(step(PlanStatus::Pending)),
            Update::Message("a".into()),
            Update::Message("b".into()),
            Update::ToolCall(ToolCall::new("t1", "ls")),
            Update::ToolCallUpdate(ToolCallUpdate {
                status: Some(ToolStatus::Failed),
                ..ToolCallUpdate::new("t1")
            }),
            Update::Plan(step(PlanStatus::Completed)),
        ] {
            let delta = domain.apply(&update).unwrap();
            assert!(shown.apply_delta(&delta), "{delta:?}");
        }
        assert_eq!(shown, domain);
    }

    #[test]
    fn a_delta_that_does_not_fit_changes_nothing() {
        let mut message = answer();
        let mut other = Message::new("m2", "general", Role::Agent, "alice");
        let delta = other.apply(&Update::Message("x".into())).unwrap();
        assert!(!message.apply_delta(&delta));
        let far = MessageDelta { index: 5, ..delta };
        let mut same = Message::new("m2", "general", Role::Agent, "alice");
        assert!(!same.apply_delta(&far));
        assert_eq!((message.parts, same.parts), (vec![], vec![]));
    }
}

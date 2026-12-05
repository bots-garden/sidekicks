// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The catalogue of event names, the same as the Go application's.
//!
//! The names are kept (`agent:state`, `message:delta`…) so logs, documentation and tests speak
//! the same language as the Go version, even though the Rust events are typed values rather than
//! a name and a JSON payload.

use std::fmt;

/// Every event Sidekicks sends to the interface.
///
/// The crate that owns the payload's types defines the event itself: [`CoreEvent`] covers the
/// configuration, agents, workspace and terminal events; the channel events are defined with the
/// channel types.
///
/// ```
/// use sidekicks_events::EventName;
///
/// assert_eq!(EventName::MessageDelta.as_str(), "message:delta");
/// assert_eq!(EventName::ALL.len(), 17);
/// ```
///
/// [`CoreEvent`]: crate::CoreEvent
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventName {
    /// The configuration file was (re)loaded, valid or not.
    ConfigChanged,
    /// An agent changed state.
    AgentState,
    /// An agent (or a sandbox command of the agent) wrote a line on its standard error.
    AgentLog,
    /// A starting agent moved to another step, or its sandbox printed a line.
    AgentProgress,
    /// A channel was created, renamed or deleted, or its members changed.
    ChannelsChanged,
    /// A message was added or finished.
    MessageUpdated,
    /// A streaming message changed.
    MessageDelta,
    /// A channel started or stopped answering, or another agent's turn began.
    TurnChanged,
    /// An agent asks to run a tool.
    PermissionRequested,
    /// A permission request was answered or cancelled.
    PermissionResolved,
    /// An agent asks the user to fill in a form.
    FormRequested,
    /// A form was answered or cancelled.
    FormResolved,
    /// The context window use of an agent in a channel changed.
    UsageChanged,
    /// An agent announced its slash commands.
    CommandsChanged,
    /// Files changed in the workspace being shown.
    WorkspaceChanged,
    /// A terminal printed something.
    TerminalOutput,
    /// A terminal's shell exited.
    TerminalExit,
}

impl EventName {
    /// Every name, in the order of the Go catalogue.
    pub const ALL: [EventName; 17] = [
        EventName::ConfigChanged,
        EventName::AgentState,
        EventName::AgentLog,
        EventName::AgentProgress,
        EventName::ChannelsChanged,
        EventName::MessageUpdated,
        EventName::MessageDelta,
        EventName::TurnChanged,
        EventName::PermissionRequested,
        EventName::PermissionResolved,
        EventName::FormRequested,
        EventName::FormResolved,
        EventName::UsageChanged,
        EventName::CommandsChanged,
        EventName::WorkspaceChanged,
        EventName::TerminalOutput,
        EventName::TerminalExit,
    ];

    /// The name as the Go application wrote it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            EventName::ConfigChanged => "config:changed",
            EventName::AgentState => "agent:state",
            EventName::AgentLog => "agent:log",
            EventName::AgentProgress => "agent:progress",
            EventName::ChannelsChanged => "channels:changed",
            EventName::MessageUpdated => "message:updated",
            EventName::MessageDelta => "message:delta",
            EventName::TurnChanged => "turn:changed",
            EventName::PermissionRequested => "permission:requested",
            EventName::PermissionResolved => "permission:resolved",
            EventName::FormRequested => "form:requested",
            EventName::FormResolved => "form:resolved",
            EventName::UsageChanged => "usage:changed",
            EventName::CommandsChanged => "commands:changed",
            EventName::WorkspaceChanged => "workspace:changed",
            EventName::TerminalOutput => "terminal:output",
            EventName::TerminalExit => "terminal:exit",
        }
    }
}

impl fmt::Display for EventName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// An event that knows its name in the catalogue.
///
/// ```
/// use sidekicks_events::{CoreEvent, EventName, Named, TerminalExit};
///
/// let event = CoreEvent::TerminalExit(TerminalExit { terminal: "t1".into() });
/// assert_eq!(event.name(), EventName::TerminalExit);
/// ```
pub trait Named {
    /// The name of this event.
    fn name(&self) -> EventName;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_name_is_listed_once_with_a_distinct_text() {
        let names: BTreeSet<_> = EventName::ALL.iter().collect();
        let texts: BTreeSet<_> = EventName::ALL.iter().map(|name| name.as_str()).collect();
        assert_eq!(names.len(), EventName::ALL.len());
        assert_eq!(texts.len(), EventName::ALL.len());
    }

    #[test]
    fn names_follow_the_go_noun_colon_verb_form() {
        for name in EventName::ALL {
            let text = name.as_str();
            let (noun, verb) = text.split_once(':').expect("a colon");
            assert!(!noun.is_empty() && !verb.is_empty(), "{text}");
            assert_eq!(text, text.to_lowercase(), "{text}");
            assert_eq!(name.to_string(), text);
        }
    }
}

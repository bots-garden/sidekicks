// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What the conversation view reads off a message: what an answer is doing, how it ended,
//! whether its agent goes in circles.

use sidekicks_app::conversation::{Message, Part, Role, StopReason, ToolStatus};

use crate::i18n::Text;

/// After this many failed tool calls in a row, the view offers to stop the agent (ADR 0001,
/// fact 4: a small model refused "never" keeps calling the same tool).
pub const STUCK_AFTER: usize = 3;

/// What an answer being written is doing, to tell the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    /// No words yet, reasoning, or between two tool calls.
    Thinking,
    /// A tool call runs.
    UsingTool,
    /// Words are being written.
    Typing,
}

impl Activity {
    /// What an answer is doing, from its last part; `None` for a finished message or one of the
    /// person.
    ///
    /// ```
    /// use sidekicks_app::conversation::{Message, Part, Role};
    /// use sidekicks_ui::conversation::Activity;
    ///
    /// let mut answer = Message::new("m1", "general", Role::Agent, "alice");
    /// assert_eq!(Activity::of(&answer), Some(Activity::Thinking));
    /// answer.parts.push(Part::Text("Hello".into()));
    /// assert_eq!(Activity::of(&answer), Some(Activity::Typing));
    /// ```
    #[must_use]
    pub fn of(message: &Message) -> Option<Self> {
        if message.role != Role::Agent || message.done {
            return None;
        }
        Some(match message.parts.last() {
            Some(Part::Text(_)) => Activity::Typing,
            Some(Part::Tool(call)) if !call.status.is_over() => Activity::UsingTool,
            _ => Activity::Thinking,
        })
    }

    /// Its text.
    #[must_use]
    pub fn text(self) -> Text {
        match self {
            Activity::Thinking => Text::MessageThinking,
            Activity::UsingTool => Text::MessageUsingTool,
            Activity::Typing => Text::MessageTyping,
        }
    }
}

/// How many tool calls failed in a row at the end of `parts`, the text and reasoning between
/// them ignored.
///
/// ```
/// use sidekicks_app::conversation::{Part, ToolCall, ToolStatus};
/// use sidekicks_ui::conversation::trailing_failures;
///
/// let failed = Part::Tool(ToolCall { status: ToolStatus::Failed, ..ToolCall::new("t1", "ls") });
/// assert_eq!(trailing_failures(&[failed.clone(), Part::Text("again".into()), failed]), 2);
/// ```
#[must_use]
pub fn trailing_failures(parts: &[Part]) -> usize {
    parts
        .iter()
        .rev()
        .filter_map(|part| match part {
            Part::Tool(call) => Some(call.status),
            _ => None,
        })
        .take_while(|status| *status == ToolStatus::Failed)
        .count()
}

/// The line under a finished message: how the answer ended, or that a queued message was
/// never sent. `None` for an answer that simply ended, and while it streams.
///
/// ```
/// use sidekicks_app::conversation::{Message, Role, StopReason};
/// use sidekicks_ui::conversation::ending;
/// use sidekicks_ui::i18n::Text;
///
/// let mut answer = Message::new("m1", "general", Role::Agent, "alice");
/// answer.done = true;
/// answer.stop_reason = Some(StopReason::MaxTokens);
/// assert_eq!(ending(&answer), Some((Text::StopMaxTokens, None)));
/// ```
#[must_use]
pub fn ending(message: &Message) -> Option<(Text, Option<String>)> {
    if !message.done {
        return None;
    }
    if message.role == Role::User {
        return (message.stop_reason == Some(StopReason::Cancelled))
            .then_some((Text::MessageNotSent, None));
    }
    if let Some(error) = &message.error {
        return Some((Text::MessageError, Some(error.clone())));
    }
    let text = match message.stop_reason? {
        StopReason::EndTurn => return None,
        StopReason::Cancelled => Text::StopCancelled,
        StopReason::MaxTokens => Text::StopMaxTokens,
        StopReason::MaxTurnRequests => Text::StopMaxTurnRequests,
        StopReason::Refusal => Text::StopRefusal,
    };
    Some((text, None))
}

/// The word for a tool call's status.
#[must_use]
pub fn tool_status(status: ToolStatus) -> Text {
    match status {
        ToolStatus::Pending => Text::ToolPending,
        ToolStatus::InProgress => Text::ToolRunning,
        ToolStatus::Completed => Text::ToolDone,
        ToolStatus::Failed => Text::ToolFailed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sidekicks_app::conversation::ToolCall;

    fn tool(status: ToolStatus) -> Part {
        Part::Tool(ToolCall {
            status,
            ..ToolCall::new("t", "ls")
        })
    }

    #[test]
    fn a_success_ends_the_run_of_failures() {
        let parts = [
            tool(ToolStatus::Failed),
            tool(ToolStatus::Completed),
            tool(ToolStatus::Failed),
        ];
        assert_eq!(trailing_failures(&parts), 1);
        assert_eq!(trailing_failures(&[Part::Text("x".into())]), 0);
    }

    #[test]
    fn a_running_tool_is_using_a_tool_and_a_finished_one_is_thinking() {
        let mut answer = Message::new("m1", "general", Role::Agent, "alice");
        answer.parts.push(tool(ToolStatus::InProgress));
        assert_eq!(Activity::of(&answer), Some(Activity::UsingTool));
        answer.parts.push(tool(ToolStatus::Failed));
        assert_eq!(Activity::of(&answer), Some(Activity::Thinking));
        answer.done = true;
        assert_eq!(Activity::of(&answer), None);
    }

    #[test]
    fn endings_of_the_person_and_of_errors() {
        let mut dropped = Message::new("m1", "general", Role::User, "");
        dropped.done = true;
        assert_eq!(ending(&dropped), None);
        dropped.stop_reason = Some(StopReason::Cancelled);
        assert_eq!(ending(&dropped), Some((Text::MessageNotSent, None)));

        let mut failed = Message::new("m2", "general", Role::Agent, "alice");
        failed.done = true;
        failed.error = Some("crashed".into());
        assert_eq!(
            ending(&failed),
            Some((Text::MessageError, Some("crashed".into())))
        );
        failed.error = None;
        failed.stop_reason = Some(StopReason::EndTurn);
        assert_eq!(ending(&failed), None);
    }
}

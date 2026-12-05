// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Sidekicks' own types for what crosses the connection. The library's types never leave the
//! crate (ADR 0003): these are built from them in `convert`.

use std::fmt;
use std::future::Future;
use std::pin::Pin;

/// Who the agent says it is, from its answer to `initialize`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentInfo {
    /// Its programmatic name (`claude-agent-acp`…); empty when the agent did not say.
    pub name: String,
    /// Its version; empty when the agent did not say.
    pub version: String,
    /// The name to show, when the agent gave one.
    pub title: Option<String>,
}

/// A session of an agent, as the agent named it in its answer to `session/new`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(pub String);

impl fmt::Display for SessionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Why a turn ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopReason {
    /// The agent finished its answer.
    EndTurn,
    /// The model reached its token limit.
    MaxTokens,
    /// The agent reached its limit of model requests in one turn.
    MaxTurnRequests,
    /// The agent refused to go on.
    Refusal,
    /// The turn was cancelled with [`Connection::cancel`](crate::Connection::cancel).
    Cancelled,
}

/// A slash command an agent offers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// Its name, without the slash.
    pub name: String,
    /// What it does.
    pub description: String,
}

/// Something the agent reports during a turn (`session/update`). Kinds Sidekicks does not use
/// yet are not passed on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update {
    /// A piece of the answer.
    Message(String),
    /// A piece of the agent's reasoning.
    Thought(String),
    /// The agent starts a tool call.
    ToolCall {
        /// The call's id, used by later updates.
        id: String,
        /// What it does, in the agent's words.
        title: String,
    },
    /// A change of a tool call started before.
    ToolCallUpdate {
        /// The call's id.
        id: String,
        /// Its new title, if it changed.
        title: Option<String>,
    },
    /// The slash commands the agent offers now.
    Commands(Vec<Command>),
}

/// What a permission option does, so the interface can order and colour them by meaning rather
/// than by position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionKind {
    /// Allow this call only.
    AllowOnce,
    /// Allow this kind of call from now on.
    AllowAlways,
    /// Refuse this call only.
    RejectOnce,
    /// Refuse this kind of call from now on.
    RejectAlways,
}

/// One answer the agent offers to a permission request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionOption {
    /// The id to give back in [`PermissionAnswer::Selected`].
    pub id: String,
    /// The label the agent gave it.
    pub name: String,
    /// What it does.
    pub kind: PermissionKind,
}

/// An agent asks whether it may run a tool call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionRequest {
    /// The session of the turn.
    pub session: SessionId,
    /// The tool call's id.
    pub tool_call: String,
    /// What the call does, in the agent's words.
    pub title: String,
    /// The answers offered.
    pub options: Vec<PermissionOption>,
}

/// The answer to a [`PermissionRequest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PermissionAnswer {
    /// The person chose the option with this id.
    Selected(String),
    /// No answer: the turn was cancelled or the dialog closed.
    Cancelled,
}

/// A future answering a permission request, resolved whenever the person answers.
pub type PendingAnswer = Pin<Box<dyn Future<Output = PermissionAnswer> + Send>>;

/// What the connection calls when the agent reports or asks something.
///
/// The methods are called from the connection's task and must return quickly: a permission is
/// answered through the returned future, which may wait as long as the person needs without
/// holding the connection (ADR 0003).
pub trait ClientHandler: Send + Sync + 'static {
    /// The agent reported `update` for `session`.
    fn update(&self, session: &SessionId, update: Update);

    /// The agent asks whether it may run a tool call.
    fn request_permission(&self, request: PermissionRequest) -> PendingAnswer;

    /// The agent wrote `line` on its standard error. Ignored unless overridden.
    fn log(&self, line: &str) {
        let _ = line;
    }
}

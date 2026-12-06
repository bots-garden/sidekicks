// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Sidekicks' own types for what crosses the connection. The library's types never leave the
//! crate (ADR 0003): these are built from them in `convert`.

use std::fmt;
use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use crate::update::{ToolKind, Update};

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

impl PermissionKind {
    /// Whether choosing it refuses the call.
    ///
    /// ```
    /// use sidekicks_acp::PermissionKind;
    ///
    /// assert!(PermissionKind::RejectAlways.is_reject());
    /// assert!(!PermissionKind::AllowAlways.is_reject());
    /// ```
    #[must_use]
    pub const fn is_reject(self) -> bool {
        matches!(
            self,
            PermissionKind::RejectOnce | PermissionKind::RejectAlways
        )
    }

    /// Where an option of this kind is shown: allow once, allow always, then "never" **before**
    /// "reject once", because a small model refused once tends to ask again and again (ADR 0001,
    /// fact 4).
    ///
    /// ```
    /// use sidekicks_acp::PermissionKind;
    ///
    /// assert!(PermissionKind::RejectAlways.rank() < PermissionKind::RejectOnce.rank());
    /// ```
    #[must_use]
    pub const fn rank(self) -> u8 {
        match self {
            PermissionKind::AllowOnce => 0,
            PermissionKind::AllowAlways => 1,
            PermissionKind::RejectAlways => 2,
            PermissionKind::RejectOnce => 3,
        }
    }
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
///
/// It carries what the agent said of the call: its kind, a title for people (`bash: ls`), its
/// raw input and the files it touches. An agent may name the call only; the channel then
/// completes the request with what it already knows of the call.
///
/// ```
/// use sidekicks_acp::{PermissionKind, PermissionOption, PermissionRequest, SessionId};
///
/// let option = |id: &str, kind| PermissionOption { id: id.into(), name: id.into(), kind };
/// let request = PermissionRequest {
///     options: vec![
///         option("reject", PermissionKind::RejectOnce),
///         option("never", PermissionKind::RejectAlways),
///         option("allow", PermissionKind::AllowOnce),
///     ],
///     ..PermissionRequest::new(SessionId("s1".into()), "t1")
/// };
/// let shown: Vec<_> = request.ordered_options().iter().map(|option| option.id.as_str()).collect();
/// assert_eq!(shown, ["allow", "never", "reject"]);
/// assert_eq!(request.reject_option().map(|option| option.id.as_str()), Some("never"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionRequest {
    /// The session of the turn.
    pub session: SessionId,
    /// The tool call's id.
    pub tool_call: String,
    /// What the call does, in the agent's words; empty when the agent did not say.
    pub title: String,
    /// What kind of call it is; `None` when the agent did not say.
    pub kind: Option<ToolKind>,
    /// The call's raw input, as JSON text (`{"command":"ls"}`); `None` when the agent did not
    /// send it.
    pub raw_input: Option<String>,
    /// What the call was given, as a person reads it: the command, the file, the address or
    /// the query found in its raw input, read as a tool call's
    /// [`input`](crate::ToolCall::input) is; `None` when the agent sent no input.
    pub input: Option<String>,
    /// The files the call reads or changes, as absolute paths.
    pub locations: Vec<PathBuf>,
    /// The answers offered, in the agent's order.
    pub options: Vec<PermissionOption>,
}

impl PermissionRequest {
    /// A request for `tool_call` that says nothing else and offers no option.
    ///
    /// ```
    /// use sidekicks_acp::{PermissionRequest, SessionId};
    ///
    /// let request = PermissionRequest::new(SessionId("s1".into()), "t1");
    /// assert!(request.title.is_empty() && request.options.is_empty());
    /// ```
    #[must_use]
    pub fn new(session: SessionId, tool_call: impl Into<String>) -> Self {
        Self {
            session,
            tool_call: tool_call.into(),
            title: String::new(),
            kind: None,
            raw_input: None,
            input: None,
            locations: Vec::new(),
            options: Vec::new(),
        }
    }

    /// The options in the order to show them ([`PermissionKind::rank`]); options of the same
    /// kind keep the agent's order.
    #[must_use]
    pub fn ordered_options(&self) -> Vec<&PermissionOption> {
        let mut options: Vec<_> = self.options.iter().collect();
        options.sort_by_key(|option| option.kind.rank());
        options
    }

    /// The option a plain "Reject" chooses: "never in this session" (`reject_always`) when the
    /// agent offers it, else "reject once"; `None` when no refusal is offered (ADR 0008,
    /// decision 6).
    #[must_use]
    pub fn reject_option(&self) -> Option<&PermissionOption> {
        self.ordered_options()
            .into_iter()
            .find(|option| option.kind.is_reject())
    }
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

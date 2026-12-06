// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Update`]: what an agent reports during a turn (`session/update`), in Sidekicks' own types.
//!
//! Go reference: `internal/acp/session.go` (`Update`, `ToolCall`, `PlanEntry`, `Usage`).

use std::path::PathBuf;

use crate::diff::Diff;

/// Something the agent reports during a turn (`session/update`). Kinds Sidekicks does not use
/// yet (modes, configuration options, session information…) are not passed on.
///
/// ```
/// use sidekicks_acp::{Update, Usage};
///
/// let update = Update::Usage(Usage { used: 53_000, size: 200_000 });
/// assert!(matches!(update, Update::Usage(usage) if usage.used == 53_000));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Update {
    /// A piece of the answer (`agent_message_chunk`).
    Message(String),
    /// A piece of the agent's reasoning (`agent_thought_chunk`).
    Thought(String),
    /// The agent starts a tool call (`tool_call`).
    ToolCall(ToolCall),
    /// A change of a tool call started before (`tool_call_update`).
    ToolCallUpdate(ToolCallUpdate),
    /// The agent's whole plan, which replaces the one it sent before (`plan`).
    Plan(Vec<PlanEntry>),
    /// How much of its context window the session uses (`usage_update`).
    Usage(Usage),
    /// The slash commands the agent offers now (`available_commands_update`).
    Commands(Vec<Command>),
}

/// A slash command an agent offers.
///
/// ```
/// use sidekicks_acp::Command;
///
/// let review = Command { name: "review".into(), description: "Review the changes".into() };
/// assert_eq!(review.name, "review");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    /// Its name, without the slash.
    pub name: String,
    /// What it does.
    pub description: String,
}

/// What kind of work a tool call does, so the interface can pick an icon.
///
/// ```
/// use sidekicks_acp::ToolKind;
///
/// assert_eq!(ToolKind::default(), ToolKind::Other);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolKind {
    /// Reads files or data.
    Read,
    /// Changes files or content.
    Edit,
    /// Removes files or data.
    Delete,
    /// Moves or renames files.
    Move,
    /// Searches for information.
    Search,
    /// Runs a command or code.
    Execute,
    /// Internal reasoning or planning.
    Think,
    /// Fetches something from the network.
    Fetch,
    /// Switches the session's mode.
    SwitchMode,
    /// Anything else, or a kind the agent did not give.
    #[default]
    Other,
}

/// Where a tool call is.
///
/// ```
/// use sidekicks_acp::ToolStatus;
///
/// assert_eq!(ToolStatus::default(), ToolStatus::Pending);
/// assert!(ToolStatus::Failed.is_over());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolStatus {
    /// Not started yet: streaming its input, or waiting for a permission.
    #[default]
    Pending,
    /// Running.
    InProgress,
    /// Finished successfully.
    Completed,
    /// Finished with an error.
    Failed,
}

impl ToolStatus {
    /// Whether the call has finished, successfully or not.
    ///
    /// ```
    /// use sidekicks_acp::ToolStatus;
    ///
    /// assert!(ToolStatus::Completed.is_over());
    /// assert!(!ToolStatus::InProgress.is_over());
    /// ```
    #[must_use]
    pub const fn is_over(self) -> bool {
        matches!(self, ToolStatus::Completed | ToolStatus::Failed)
    }
}

/// A tool call, as the agent last described it.
///
/// ```
/// use sidekicks_acp::{ToolCall, ToolCallUpdate, ToolKind, ToolStatus};
///
/// let mut call = ToolCall::new("t1", "bash: ls");
/// call.kind = ToolKind::Execute;
/// call.apply(&ToolCallUpdate { status: Some(ToolStatus::Completed), ..ToolCallUpdate::new("t1") });
/// assert_eq!((call.title.as_str(), call.status), ("bash: ls", ToolStatus::Completed));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCall {
    /// The call's id, used by later updates and by permission requests.
    pub id: String,
    /// What it does, in the agent's words.
    pub title: String,
    /// What kind of work it does.
    pub kind: ToolKind,
    /// Where it is.
    pub status: ToolStatus,
    /// What the tool was given, as a person reads it (the command, the file, the address…);
    /// `None` when the agent did not say.
    pub input: Option<String>,
    /// What the tool gave back, as text; empty while there is none.
    pub output: String,
    /// The files the call reads or changes.
    pub locations: Vec<PathBuf>,
    /// The changes it makes, or proposes, to files.
    pub diffs: Vec<Diff>,
}

impl ToolCall {
    /// A pending call of kind [`ToolKind::Other`].
    ///
    /// ```
    /// use sidekicks_acp::{ToolCall, ToolStatus};
    ///
    /// assert_eq!(ToolCall::new("t1", "read").status, ToolStatus::Pending);
    /// ```
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            kind: ToolKind::default(),
            status: ToolStatus::default(),
            input: None,
            output: String::new(),
            locations: Vec::new(),
            diffs: Vec::new(),
        }
    }

    /// Takes in the fields `update` gives; the others stay as they were. The output, the
    /// locations and the diffs it gives replace the former ones whole, as the protocol says.
    ///
    /// ```
    /// use sidekicks_acp::{ToolCall, ToolCallUpdate};
    ///
    /// let mut call = ToolCall::new("t1", "read");
    /// call.apply(&ToolCallUpdate { title: Some("read README.md".into()), ..ToolCallUpdate::new("t1") });
    /// assert_eq!(call.title, "read README.md");
    /// ```
    pub fn apply(&mut self, update: &ToolCallUpdate) {
        if let Some(title) = &update.title {
            self.title.clone_from(title);
        }
        if let Some(kind) = update.kind {
            self.kind = kind;
        }
        if let Some(status) = update.status {
            self.status = status;
        }
        if let Some(input) = &update.input {
            self.input = Some(input.clone());
        }
        if let Some(output) = &update.output {
            self.output.clone_from(output);
        }
        if let Some(locations) = &update.locations {
            self.locations.clone_from(locations);
        }
        if let Some(diffs) = &update.diffs {
            self.diffs.clone_from(diffs);
        }
    }
}

/// A change of a tool call: `None` fields are unchanged.
///
/// ```
/// use sidekicks_acp::{ToolCall, ToolCallUpdate, ToolStatus};
///
/// let update = ToolCallUpdate { status: Some(ToolStatus::InProgress), ..ToolCallUpdate::new("t1") };
/// // An update of a call never announced stands for the whole call.
/// assert_eq!(ToolCall::from(update).status, ToolStatus::InProgress);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolCallUpdate {
    /// The call's id.
    pub id: String,
    /// Its new title.
    pub title: Option<String>,
    /// Its new kind.
    pub kind: Option<ToolKind>,
    /// Its new status.
    pub status: Option<ToolStatus>,
    /// Its new input.
    pub input: Option<String>,
    /// Its whole output so far.
    pub output: Option<String>,
    /// Its new locations.
    pub locations: Option<Vec<PathBuf>>,
    /// Its new diffs.
    pub diffs: Option<Vec<Diff>>,
}

impl ToolCallUpdate {
    /// An update of call `id` that changes nothing yet.
    ///
    /// ```
    /// use sidekicks_acp::ToolCallUpdate;
    ///
    /// assert_eq!(ToolCallUpdate::new("t1").title, None);
    /// ```
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            ..Self::default()
        }
    }
}

impl From<ToolCallUpdate> for ToolCall {
    /// The call an update describes when the call was never announced: the missing fields take
    /// their defaults.
    fn from(update: ToolCallUpdate) -> Self {
        let mut call = ToolCall::new(update.id.clone(), String::new());
        call.apply(&update);
        call
    }
}

/// How important a step of the plan is.
///
/// ```
/// use sidekicks_acp::PlanPriority;
///
/// assert_ne!(PlanPriority::High, PlanPriority::Low);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanPriority {
    /// Critical to the goal.
    High,
    /// Important but not critical.
    Medium,
    /// Nice to have.
    Low,
}

/// Where a step of the plan is.
///
/// ```
/// use sidekicks_acp::PlanStatus;
///
/// assert_ne!(PlanStatus::Pending, PlanStatus::Completed);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PlanStatus {
    /// Not started.
    Pending,
    /// Being worked on.
    InProgress,
    /// Done.
    Completed,
}

/// One step of the agent's plan.
///
/// ```
/// use sidekicks_acp::{PlanEntry, PlanPriority, PlanStatus};
///
/// let step = PlanEntry {
///     content: "Read the code".into(),
///     priority: PlanPriority::High,
///     status: PlanStatus::InProgress,
/// };
/// assert_eq!(step.content, "Read the code");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanEntry {
    /// What the step does.
    pub content: String,
    /// How important it is.
    pub priority: PlanPriority,
    /// Where it is.
    pub status: PlanStatus,
}

/// How much of its context window a session uses, in tokens.
///
/// ```
/// use sidekicks_acp::Usage;
///
/// let usage = Usage { used: 50_000, size: 200_000 };
/// assert_eq!(usage.percent(), Some(25));
/// assert_eq!(Usage { used: 10, size: 0 }.percent(), None);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Usage {
    /// Tokens in the context now.
    pub used: u64,
    /// The size of the context window; 0 when the agent did not say.
    pub size: u64,
}

impl Usage {
    /// The share of the window in use, rounded down, or `None` when the size is unknown.
    ///
    /// ```
    /// use sidekicks_acp::Usage;
    ///
    /// assert_eq!(Usage { used: 1, size: 3 }.percent(), Some(33));
    /// ```
    #[must_use]
    pub fn percent(self) -> Option<u64> {
        (self.size > 0).then(|| self.used.saturating_mul(100) / self.size)
    }
}

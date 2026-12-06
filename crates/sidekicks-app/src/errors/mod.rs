// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Errors in plain words: which known failure an error is, so the interface can say what went
//! wrong and what to do, the technical text kept for the curious (Go: `lib/errors.ts`).
//!
//! The errors of the agents, of ACP, of `sbx` and of the configuration are technical. An
//! [`Explanation`] says which entry of the catalogue an error is ([`ErrorKind`]), with the
//! values its texts need (a program, a sandbox, a limit…) and the raw text. The texts
//! themselves — the message and the action, in English and in French — belong to the interface
//! (`sidekicks_ui::errors`).
//!
//! An error arrives either typed ([`AgentError`](sidekicks_acp::AgentError),
//! [`ManagerError`](sidekicks_agents::ManagerError), [`ConfigError`](sidekicks_config::ConfigError),
//! [`EditError`](sidekicks_config::EditError): `Explanation::from(&error)`), or as the text the
//! interface was given (an agent's error state, the error of a turn): [`explain`] recognises it.
//! An error that is no known one is [`ErrorKind::Unknown`]: the interface shows its text as it
//! is.
//!
//! ```
//! use sidekicks_app::errors::{ErrorKind, explain};
//!
//! let explanation = explain("unknown agent: zoe");
//! assert_eq!(explanation.kind(), ErrorKind::UnknownAgent);
//! assert_eq!(explanation.value("agent"), Some("zoe"));
//! assert_eq!(explanation.detail(), "unknown agent: zoe");
//! ```

mod rules;
mod typed;

pub use rules::explain;
pub use sidekicks_acp::AgentError;
pub use sidekicks_agents::ManagerError;

/// An entry of the catalogue of errors: one known failure, whose message and action the
/// interface writes. The reference page "Error messages" lists them with their texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// `sbx` needs the person to be signed in to Docker.
    SbxNotSignedIn,
    /// The `sbx` program cannot be started: Docker Sandboxes is not installed, or not found.
    SbxMissing,
    /// The agent's sbx sandbox does not exist. Value: `sandbox`.
    SandboxMissing,
    /// The agent's runtime is `local` or `container`, which Sidekicks does not run (CLAUDE.md
    /// rule 9). Value: `runtime`.
    UnsupportedRuntime,
    /// The agent's program cannot be found. Value: `program`.
    ProgramNotFound,
    /// The agent's program is not executable. Value: `program`.
    ProgramNotExecutable,
    /// The agent's program could not be started, for another reason. Value: `program`.
    StartFailed,
    /// The agent did not finish its start in time. Value: `seconds`.
    NoAnswer,
    /// The agent speaks another version of ACP than 1.
    ProtocolRefused,
    /// The agent is not signed in to its service (no key, no account).
    AuthRequired,
    /// The agent cannot reach a service (its model server, a network policy).
    Unreachable,
    /// The agent's process stopped on its own: a crash, or a kill from outside.
    AgentStopped,
    /// The agent answered with an error.
    AgentReported,
    /// The agent was stopped while it was starting.
    StoppedWhileStarting,
    /// No agent of the configuration has this name. Value: `agent`.
    UnknownAgent,
    /// Every running agent is busy and the limit of running agents is reached. Value: `limit`.
    LimitReached,
    /// Sidekicks is quitting.
    ShuttingDown,
    /// The configuration has mistakes: it was not saved or not used.
    ConfigInvalid,
    /// The configuration file cannot be read. Value: `file`.
    ConfigUnreadable,
    /// The configuration file cannot be written. Value: `file`.
    ConfigUnwritable,
    /// No known failure: the text is shown as it is.
    Unknown,
}

impl ErrorKind {
    /// Every entry, in the order of the reference page.
    pub const ALL: &'static [ErrorKind] = &[
        Self::SbxNotSignedIn,
        Self::SbxMissing,
        Self::SandboxMissing,
        Self::UnsupportedRuntime,
        Self::ProgramNotFound,
        Self::ProgramNotExecutable,
        Self::StartFailed,
        Self::NoAnswer,
        Self::ProtocolRefused,
        Self::AuthRequired,
        Self::Unreachable,
        Self::AgentStopped,
        Self::AgentReported,
        Self::StoppedWhileStarting,
        Self::UnknownAgent,
        Self::LimitReached,
        Self::ShuttingDown,
        Self::ConfigInvalid,
        Self::ConfigUnreadable,
        Self::ConfigUnwritable,
        Self::Unknown,
    ];

    /// The names of the values an explanation of this kind carries: the `{variables}` its texts
    /// may use.
    ///
    /// ```
    /// use sidekicks_app::errors::ErrorKind;
    ///
    /// assert_eq!(ErrorKind::SandboxMissing.variables(), ["sandbox"]);
    /// assert!(ErrorKind::AgentStopped.variables().is_empty());
    /// ```
    #[must_use]
    pub fn variables(self) -> &'static [&'static str] {
        match self {
            Self::SandboxMissing => &["sandbox"],
            Self::UnsupportedRuntime => &["runtime"],
            Self::ProgramNotFound | Self::ProgramNotExecutable | Self::StartFailed => &["program"],
            Self::NoAnswer => &["seconds"],
            Self::UnknownAgent => &["agent"],
            Self::LimitReached => &["limit"],
            Self::ConfigUnreadable | Self::ConfigUnwritable => &["file"],
            _ => &[],
        }
    }
}

/// Which known failure an error is, the values its texts need, and its technical text.
///
/// ```
/// use sidekicks_app::errors::{ErrorKind, Explanation};
///
/// let explanation =
///     Explanation::new(ErrorKind::ConfigUnreadable, vec![("file", "/c.yaml".into())], "No such file");
/// assert_eq!(explanation.value("file"), Some("/c.yaml"));
/// assert_eq!(explanation.values(), [("file", "/c.yaml")]);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explanation {
    kind: ErrorKind,
    values: Vec<(&'static str, String)>,
    detail: String,
}

impl Explanation {
    /// An explanation of kind `kind`, with the `values` its texts use and the technical
    /// `detail`.
    #[must_use]
    pub fn new(
        kind: ErrorKind,
        values: Vec<(&'static str, String)>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            kind,
            values,
            detail: detail.into().trim().to_owned(),
        }
    }

    /// Which entry of the catalogue it is.
    #[must_use]
    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// The values of its texts, as `(name, value)` pairs.
    #[must_use]
    pub fn values(&self) -> Vec<(&'static str, &str)> {
        self.values
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect()
    }

    /// The value called `name`, if it has one.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(each, _)| *each == name)
            .map(|(_, value)| value.as_str())
    }

    /// The technical text, as the error wrote it: folded under "Technical details", or shown as
    /// it is for an [`ErrorKind::Unknown`] error.
    #[must_use]
    pub fn detail(&self) -> &str {
        &self.detail
    }
}

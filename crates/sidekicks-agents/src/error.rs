// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`ManagerError`] and the messages the manager writes for people.

use std::fmt;
use std::time::Duration;

use sidekicks_config::{Language, RuntimeKind};

/// Why the manager refused or failed to give an agent. Its `Display` is a message in English
/// for a person.
///
/// ```
/// use sidekicks_agents::ManagerError;
///
/// let error = ManagerError::LimitReached { busy: vec!["alice".into(), "bob".into()], limit: 2 };
/// assert_eq!(
///     error.to_string(),
///     "too many agents running: 2 agent(s) busy (alice, bob), the limit is 2"
/// );
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManagerError {
    /// No agent has this name in the configuration.
    UnknownAgent {
        /// The name asked for.
        agent: String,
    },
    /// The agent's runtime is not supported: it is never started.
    Unsupported {
        /// The agent.
        agent: String,
        /// The message of its error state, in the interface language.
        message: String,
    },
    /// `limits.maxRunningAgents` agents are running and every one of them is busy.
    LimitReached {
        /// The running agents, in the order of the configuration.
        busy: Vec<String>,
        /// The limit.
        limit: usize,
    },
    /// The start failed; the agent is in the error state.
    StartFailed {
        /// The agent.
        agent: String,
        /// Why, as its error state says.
        message: String,
    },
    /// The agent was stopped while it was starting.
    StoppedWhileStarting {
        /// The agent.
        agent: String,
    },
    /// Sidekicks is quitting: no agent is given any more.
    ShuttingDown,
}

impl fmt::Display for ManagerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownAgent { agent } => write!(formatter, "unknown agent: {agent}"),
            Self::Unsupported { message, .. } | Self::StartFailed { message, .. } => {
                formatter.write_str(message)
            }
            Self::LimitReached { busy, limit } => write!(
                formatter,
                "too many agents running: {} agent(s) busy ({}), the limit is {limit}",
                busy.len(),
                busy.join(", ")
            ),
            Self::StoppedWhileStarting { agent } => {
                write!(formatter, "the agent {agent} was stopped while starting")
            }
            Self::ShuttingDown => formatter.write_str("Sidekicks is quitting"),
        }
    }
}

impl std::error::Error for ManagerError {}

/// The error message of an agent whose runtime Sidekicks does not run (CLAUDE.md rule 9).
///
/// ```
/// use sidekicks_agents::unsupported_runtime;
/// use sidekicks_config::{Language, RuntimeKind};
///
/// let english = unsupported_runtime(RuntimeKind::Local, Language::En);
/// assert!(english.contains("only agents in Docker sandboxes are supported"));
/// let french = unsupported_runtime(RuntimeKind::Container, Language::Fr);
/// assert!(french.contains("seuls les agents dans des sandboxes Docker sont pris en charge"));
/// ```
#[must_use]
pub fn unsupported_runtime(kind: RuntimeKind, language: Language) -> String {
    match language {
        Language::En => format!(
            "This agent uses the runtime \"{kind}\", which Sidekicks does not run: only agents \
             in Docker sandboxes are supported (runtime: type: sbx). Its entry is kept in the \
             configuration as written."
        ),
        Language::Fr => format!(
            "Cet agent utilise le runtime « {kind} », que Sidekicks ne lance pas : seuls les \
             agents dans des sandboxes Docker sont pris en charge (runtime: type: sbx). Son \
             entrée est gardée telle quelle dans la configuration."
        ),
    }
}

/// The error message of an agent that did not finish its start in time.
pub(crate) fn start_timed_out(timeout: Duration) -> String {
    format!(
        "The agent did not answer within {} seconds of its start. Check that its sandbox \
         exists and that its program speaks ACP on its standard input and output.",
        timeout.as_secs()
    )
}

/// The reason given when an agent's process ended on its own without saying why.
pub(crate) const STOPPED_ON_ITS_OWN: &str = "the agent stopped";

/// The log line written when an agent did not end within the grace period.
pub(crate) fn killed_after(grace: Duration) -> String {
    format!(
        "sidekicks: the agent did not stop within {} seconds and was killed",
        grace.as_secs()
    )
}

/// The log line written when an `afterStop` command was cut at its timeout.
pub(crate) fn after_stop_timed_out(timeout: Duration) -> String {
    format!(
        "afterStop: stopped after {} seconds, its time limit",
        timeout.as_secs()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unsupported_message_names_the_runtime_in_both_languages() {
        for language in [Language::En, Language::Fr] {
            let text = unsupported_runtime(RuntimeKind::Container, language);
            assert!(text.contains("container"), "{text}");
            assert!(text.contains("Docker"), "{text}");
        }
    }

    #[test]
    fn errors_with_a_message_show_it_as_is() {
        let error = ManagerError::StartFailed {
            agent: "alice".into(),
            message: "no sandbox".into(),
        };
        assert_eq!(error.to_string(), "no sandbox");
        assert_eq!(
            ManagerError::UnknownAgent {
                agent: "zoe".into()
            }
            .to_string(),
            "unknown agent: zoe"
        );
    }

    #[test]
    fn the_timeout_messages_give_seconds() {
        assert!(start_timed_out(Duration::from_secs(30)).contains("30 seconds"));
        assert!(killed_after(Duration::from_secs(5)).contains("5 seconds"));
        assert!(after_stop_timed_out(Duration::from_secs(30)).contains("30 seconds"));
    }
}

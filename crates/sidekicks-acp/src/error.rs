// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`AgentError`]: what went wrong, said so that a person knows what to do.

use std::fmt;

/// Something went wrong with an agent. Its `Display` is a message for a person: what happened
/// and what to look at.
///
/// ```
/// use sidekicks_acp::AgentError;
///
/// let error = AgentError::UnsupportedProtocol { detail: "the agent answered 2".into() };
/// assert!(error.to_string().contains("version 1"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AgentError {
    /// The program could not be started.
    Start {
        /// The program that was run.
        program: String,
        /// What the system said.
        detail: String,
    },
    /// The agent speaks another version of ACP than 1.
    UnsupportedProtocol {
        /// What the protocol library said.
        detail: String,
    },
    /// The agent stopped, or closed the connection, while Sidekicks was talking to it.
    Exited {
        /// The reason, with the last lines the agent wrote on its standard error when known.
        detail: String,
    },
    /// The agent answered a request with an error.
    Agent {
        /// The agent's message.
        message: String,
    },
}

/// Words in an agent's error that usually mean it could not reach a service of the machine,
/// which from inside a sandbox is often the network policy (ADR 0003).
const NETWORK_HINTS: [&str; 5] = [
    "authentication",
    "connection refused",
    "could not connect",
    "network",
    "timed out",
];

impl fmt::Display for AgentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AgentError::Start { program, detail } => write!(
                formatter,
                "Sidekicks could not start `{program}`: {detail}. Check that it is installed and \
                 on the PATH (for an agent in a sandbox, that Docker sbx is installed)."
            ),
            AgentError::UnsupportedProtocol { detail } => write!(
                formatter,
                "This agent speaks a version of the Agent Client Protocol other than version 1, \
                 the only one Sidekicks supports ({detail}). Update the agent, or check that its \
                 command starts it in ACP mode."
            ),
            AgentError::Exited { detail } => write!(formatter, "The agent stopped: {detail}"),
            AgentError::Agent { message } => {
                write!(formatter, "The agent reported an error: {message}")?;
                let lower = message.to_lowercase();
                if NETWORK_HINTS.iter().any(|hint| lower.contains(hint)) {
                    formatter.write_str(
                        " If the agent runs in an sbx sandbox, a service of this machine may be \
                         blocked by the sandbox's network policy: look at `sbx policy log`.",
                    )?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for AgentError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_error_names_the_program_and_what_to_check() {
        let error = AgentError::Start {
            program: "sbx".into(),
            detail: "No such file or directory".into(),
        };
        let text = error.to_string();
        assert!(text.contains("`sbx`"), "{text}");
        assert!(text.contains("PATH"), "{text}");
    }

    #[test]
    fn an_agent_error_about_authentication_points_at_the_network_policy() {
        let error = AgentError::Agent {
            message: "llamacpp: authentication failed ($LLAMA_API_KEY)".into(),
        };
        assert!(error.to_string().contains("sbx policy log"));
    }

    #[test]
    fn an_ordinary_agent_error_has_no_network_hint() {
        let error = AgentError::Agent {
            message: "exceeded maximum tool call iterations (40)".into(),
        };
        assert!(!error.to_string().contains("sbx policy"));
    }
}

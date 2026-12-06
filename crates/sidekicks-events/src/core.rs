// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The events whose payloads are plain data: configuration, agents, workspace and terminals.
//!
//! Their fields follow the Go payloads (`internal/events`, `internal/workspace`).

use std::time::SystemTime;

use crate::catalogue::{EventName, Named};
use crate::coalesce::Coalesce;

/// The configuration file was (re)loaded (`config:changed`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigChanged {
    /// Absolute path of the configuration file.
    pub path: String,
    /// `false` when the file could not be loaded; the previous configuration then stays in use.
    pub valid: bool,
    /// One message per problem, in the interface language.
    pub problems: Vec<String>,
    /// The names of the agents of the configuration in use, in its order.
    pub agents: Vec<String>,
    /// The names of its channels, in its order.
    pub channels: Vec<String>,
    /// The running agents this reload changed (their definition, or the tools offered to
    /// them): they keep the old one until restarted ("restart to apply").
    pub restart_to_apply: Vec<String>,
}

/// The states of an agent, as the Agents panel shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AgentStatus {
    /// No process; the initial state.
    Stopped,
    /// The process is launched and the ACP handshake is in progress.
    Starting,
    /// Running and idle.
    Ready,
    /// Running and used by at least one conversation.
    Busy,
    /// The start failed, or the process exited on its own; [`AgentState::error`] says why.
    Error,
}

/// An agent changed state (`agent:state`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentState {
    /// The agent's name.
    pub agent: String,
    /// The new state.
    pub status: AgentStatus,
    /// Why the agent is in the error state; `None` otherwise.
    pub error: Option<String>,
}

impl AgentState {
    /// A state change without an error.
    ///
    /// ```
    /// use sidekicks_events::{AgentState, AgentStatus};
    ///
    /// let ready = AgentState::new("alice", AgentStatus::Ready);
    /// assert_eq!(ready.error, None);
    /// ```
    pub fn new(agent: impl Into<String>, status: AgentStatus) -> Self {
        Self {
            agent: agent.into(),
            status,
            error: None,
        }
    }

    /// The error state, with the reason shown to the person.
    ///
    /// ```
    /// use sidekicks_events::{AgentState, AgentStatus};
    ///
    /// let failed = AgentState::failed("alice", "the sandbox does not exist");
    /// assert_eq!(failed.status, AgentStatus::Error);
    /// ```
    pub fn failed(agent: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            agent: agent.into(),
            status: AgentStatus::Error,
            error: Some(error.into()),
        }
    }
}

/// An agent wrote a line on its standard error (`agent:log`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentLog {
    /// The agent's name.
    pub agent: String,
    /// The line, without its end of line.
    pub line: String,
}

impl AgentLog {
    /// A log line of `agent`.
    ///
    /// ```
    /// use sidekicks_events::AgentLog;
    ///
    /// assert_eq!(AgentLog::new("alice", "listening").line, "listening");
    /// ```
    pub fn new(agent: impl Into<String>, line: impl Into<String>) -> Self {
        Self {
            agent: agent.into(),
            line: line.into(),
        }
    }
}

/// The steps of an agent's start, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StartStep {
    /// Its sandbox is looked at.
    Checking,
    /// Its sandbox is created or started.
    Preparing,
    /// Its program starts and answers ACP's `initialize`.
    Connecting,
}

/// Where the start of an agent is (`agent:progress`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentProgress {
    /// The agent's name.
    pub agent: String,
    /// The current step.
    pub step: StartStep,
    /// The last line printed by `sbx` or the agent.
    pub line: String,
    /// When the start began, to show the time elapsed.
    pub since: SystemTime,
}

/// Files changed in an agent's folder (`workspace:changed`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkspaceChanged {
    /// The agent whose files changed.
    pub agent: String,
}

/// A terminal printed something (`terminal:output`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalOutput {
    /// The terminal's id.
    pub terminal: String,
    /// What it printed, as received.
    pub data: String,
}

/// A terminal's shell exited (`terminal:exit`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalExit {
    /// The terminal's id.
    pub terminal: String,
}

/// The events of this crate's catalogue whose payloads are plain data.
///
/// The application wraps it, next to the channel events, in its own event type.
///
/// ```
/// use sidekicks_events::{CoreEvent, EventName, Named, WorkspaceChanged};
///
/// let event = CoreEvent::WorkspaceChanged(WorkspaceChanged { agent: "alice".into() });
/// assert_eq!(event.name(), EventName::WorkspaceChanged);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreEvent {
    /// `config:changed`
    ConfigChanged(ConfigChanged),
    /// `agent:state`
    AgentState(AgentState),
    /// `agent:log`
    AgentLog(AgentLog),
    /// `agent:progress`
    AgentProgress(AgentProgress),
    /// `workspace:changed`
    WorkspaceChanged(WorkspaceChanged),
    /// `terminal:output`
    TerminalOutput(TerminalOutput),
    /// `terminal:exit`
    TerminalExit(TerminalExit),
}

impl Named for CoreEvent {
    fn name(&self) -> EventName {
        match self {
            CoreEvent::ConfigChanged(_) => EventName::ConfigChanged,
            CoreEvent::AgentState(_) => EventName::AgentState,
            CoreEvent::AgentLog(_) => EventName::AgentLog,
            CoreEvent::AgentProgress(_) => EventName::AgentProgress,
            CoreEvent::WorkspaceChanged(_) => EventName::WorkspaceChanged,
            CoreEvent::TerminalOutput(_) => EventName::TerminalOutput,
            CoreEvent::TerminalExit(_) => EventName::TerminalExit,
        }
    }
}

/// What merges, and why:
///
/// - terminal output of the same terminal is appended (the Go version grouped it every 16 ms);
/// - the state or the start progress of the same agent: the last one wins, the interface shows
///   only the current one;
/// - two reloads of the configuration: the last one wins, but the agents to restart of both are
///   kept;
/// - two changes of the same agent's folder are one change.
///
/// Log lines and terminal exits never merge.
impl Coalesce for CoreEvent {
    fn absorb(&mut self, next: Self) -> Result<(), Self> {
        match (self, next) {
            (CoreEvent::TerminalOutput(current), CoreEvent::TerminalOutput(next))
                if current.terminal == next.terminal =>
            {
                current.data.push_str(&next.data);
                Ok(())
            }
            (CoreEvent::AgentState(current), CoreEvent::AgentState(next))
                if current.agent == next.agent =>
            {
                *current = next;
                Ok(())
            }
            (CoreEvent::AgentProgress(current), CoreEvent::AgentProgress(next))
                if current.agent == next.agent =>
            {
                *current = next;
                Ok(())
            }
            (CoreEvent::ConfigChanged(current), CoreEvent::ConfigChanged(mut next)) => {
                for agent in current.restart_to_apply.drain(..) {
                    if !next.restart_to_apply.contains(&agent) {
                        next.restart_to_apply.push(agent);
                    }
                }
                *current = next;
                Ok(())
            }
            (CoreEvent::WorkspaceChanged(current), CoreEvent::WorkspaceChanged(next))
                if current.agent == next.agent =>
            {
                Ok(())
            }
            (_, next) => Err(next),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coalesce::coalesce;

    fn output(terminal: &str, data: &str) -> CoreEvent {
        CoreEvent::TerminalOutput(TerminalOutput {
            terminal: terminal.into(),
            data: data.into(),
        })
    }

    fn state(agent: &str, status: AgentStatus) -> CoreEvent {
        CoreEvent::AgentState(AgentState::new(agent, status))
    }

    fn log(agent: &str, line: &str) -> CoreEvent {
        CoreEvent::AgentLog(AgentLog::new(agent, line))
    }

    fn progress(agent: &str, step: StartStep) -> CoreEvent {
        CoreEvent::AgentProgress(AgentProgress {
            agent: agent.into(),
            step,
            line: String::new(),
            since: SystemTime::UNIX_EPOCH,
        })
    }

    fn config(valid: bool) -> CoreEvent {
        CoreEvent::ConfigChanged(ConfigChanged {
            path: "/config.yaml".into(),
            valid,
            problems: Vec::new(),
            agents: Vec::new(),
            channels: Vec::new(),
            restart_to_apply: Vec::new(),
        })
    }

    fn workspace(agent: &str) -> CoreEvent {
        CoreEvent::WorkspaceChanged(WorkspaceChanged {
            agent: agent.into(),
        })
    }

    #[test]
    fn output_of_one_terminal_is_appended_in_order() {
        let merged = coalesce(vec![
            output("t1", "a"),
            output("t1", "b"),
            output("t1", "c"),
        ]);
        assert_eq!(merged, [output("t1", "abc")]);
    }

    #[test]
    fn output_of_two_terminals_stays_apart() {
        let merged = coalesce(vec![output("t1", "a"), output("t2", "b")]);
        assert_eq!(merged, [output("t1", "a"), output("t2", "b")]);
    }

    #[test]
    fn the_last_state_of_an_agent_wins() {
        let merged = coalesce(vec![
            state("alice", AgentStatus::Starting),
            state("alice", AgentStatus::Ready),
            state("bob", AgentStatus::Starting),
        ]);
        assert_eq!(
            merged,
            [
                state("alice", AgentStatus::Ready),
                state("bob", AgentStatus::Starting)
            ]
        );
    }

    #[test]
    fn the_last_progress_of_an_agent_wins() {
        let merged = coalesce(vec![
            progress("alice", StartStep::Checking),
            progress("alice", StartStep::Connecting),
        ]);
        assert_eq!(merged, [progress("alice", StartStep::Connecting)]);
    }

    #[test]
    fn the_last_configuration_reload_wins() {
        assert_eq!(coalesce(vec![config(false), config(true)]), [config(true)]);
    }

    #[test]
    fn merged_reloads_keep_every_agent_to_restart() {
        let restart = |agents: &[&str]| {
            let CoreEvent::ConfigChanged(mut changed) = config(true) else {
                unreachable!()
            };
            changed.restart_to_apply = agents.iter().map(|&agent| agent.to_owned()).collect();
            CoreEvent::ConfigChanged(changed)
        };
        let merged = coalesce(vec![restart(&["a", "b"]), restart(&["b", "c"])]);
        assert_eq!(merged, [restart(&["b", "c", "a"])]);
    }

    #[test]
    fn two_changes_of_one_folder_are_one_change() {
        let merged = coalesce(vec![
            workspace("alice"),
            workspace("alice"),
            workspace("bob"),
        ]);
        assert_eq!(merged, [workspace("alice"), workspace("bob")]);
    }

    #[test]
    fn log_lines_never_merge() {
        let merged = coalesce(vec![log("alice", "one"), log("alice", "two")]);
        assert_eq!(merged, [log("alice", "one"), log("alice", "two")]);
    }

    #[test]
    fn a_terminal_exit_is_never_merged_into_its_output() {
        let exit = CoreEvent::TerminalExit(TerminalExit {
            terminal: "t1".into(),
        });
        let merged = coalesce(vec![output("t1", "bye"), exit.clone(), output("t1", "?")]);
        assert_eq!(merged, [output("t1", "bye"), exit, output("t1", "?")]);
    }

    #[test]
    fn every_core_event_has_its_catalogue_name() {
        let events = [
            (config(true), "config:changed"),
            (state("a", AgentStatus::Busy), "agent:state"),
            (log("a", "l"), "agent:log"),
            (progress("a", StartStep::Preparing), "agent:progress"),
            (workspace("a"), "workspace:changed"),
            (output("t", "d"), "terminal:output"),
            (
                CoreEvent::TerminalExit(TerminalExit {
                    terminal: "t".into(),
                }),
                "terminal:exit",
            ),
        ];
        for (event, name) in events {
            assert_eq!(event.name().as_str(), name);
        }
    }

    #[test]
    fn a_failed_state_carries_its_reason() {
        let failed = AgentState::failed("alice", "no sandbox");
        assert_eq!(failed.status, AgentStatus::Error);
        assert_eq!(failed.error.as_deref(), Some("no sandbox"));
    }
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Agents`]: the agents' list and the log shown, as signals every view reads, kept up to date
//! by the events of the bus.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use sidekicks_app::agents::{AgentService, AgentSummary, LogWatching};
use sidekicks_app::events::{
    AgentLog, AgentProgress, AgentState, AgentStatus, ConfigChanged, CoreEvent, StartStep,
};
use zgui::prelude::*;
use zgui::reactive::{provide_context, use_context};

/// How many lines of a log are shown: as many as the agent manager keeps.
pub const LOG_LINES: usize = 200;

/// One line of the log shown, with its number since the watch began (its identity in the list).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    /// Its number, unique in the log shown.
    pub number: u64,
    /// The text, without its end of line.
    pub text: String,
}

/// The log shown by the Logs panel: whose, and its last lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownLog {
    /// The agent whose log it is; `None` when no log is shown.
    pub agent: Option<String>,
    /// The last [`LOG_LINES`] lines, oldest first.
    pub lines: Vec<LogLine>,
    next: u64,
}

impl ShownLog {
    /// The log of `agent`, starting with `lines`, numbered from `first` (numbers are never
    /// reused from one log to the next, so a line of the new log is never taken for one of the
    /// old).
    fn of(agent: Option<String>, lines: &[String], first: u64) -> Self {
        let mut log = Self {
            agent,
            lines: Vec::new(),
            next: first,
        };
        for line in lines {
            log.push(line.clone());
        }
        log
    }

    /// Adds `text` after the others, dropping the oldest lines beyond [`LOG_LINES`].
    fn push(&mut self, text: String) {
        self.lines.push(LogLine {
            number: self.next,
            text,
        });
        self.next += 1;
        let excess = self.lines.len().saturating_sub(LOG_LINES);
        self.lines.drain(..excess);
    }
}

/// The agents as the interface shows them, provided once by the application
/// ([`Agents::provide`]) and read by the Agents panel, the Logs panel and the status bar
/// ([`use_agents`]). [`Agents::apply`] keeps it up to date from the event bus.
///
/// ```no_run
/// use std::sync::Arc;
/// use sidekicks_app::agents::{AgentService, AgentSummary, LogWatching};
/// use sidekicks_app::events::{channel, CoreEvent};
/// use sidekicks_ui::agents::Agents;
/// use sidekicks_ui::bridge::drain_events;
///
/// struct Nobody;
/// impl AgentService for Nobody {
///     fn agents(&self) -> Vec<AgentSummary> { Vec::new() }
///     fn watch_log(&self, _agent: &str) -> Option<LogWatching> { None }
///     fn start(&self, _agent: &str) {}
///     fn stop(&self, _agent: &str) {}
///     fn restart(&self, _agent: &str) {}
/// }
///
/// let (_emitter, receiver) = channel::<CoreEvent>();
/// let agents = Agents::new(Arc::new(Nobody)).provide();
/// drain_events(receiver, move |batch| agents.apply(&batch));
/// ```
#[derive(Clone, Copy)]
pub struct Agents {
    service: StoredValue<Arc<dyn AgentService>>,
    list: RwSignal<Vec<AgentSummary>>,
    log: RwSignal<ShownLog>,
    steps: RwSignal<HashMap<String, StartStep>>,
    outdated: RwSignal<HashSet<String>>,
    direct: RwSignal<Option<String>>,
    agent_view: RwSignal<Option<String>>,
}

impl Agents {
    /// The agents of `service`, read once now; the events keep them up to date.
    #[must_use]
    pub fn new(service: Arc<dyn AgentService>) -> Self {
        let list = RwSignal::new(service.agents());
        Self {
            service: StoredValue::new(service),
            list,
            log: RwSignal::new(ShownLog::default()),
            steps: RwSignal::new(HashMap::new()),
            outdated: RwSignal::new(HashSet::new()),
            direct: RwSignal::new(None),
            agent_view: RwSignal::new(None),
        }
    }

    /// Makes these agents the ones of the views built in the current scope and below.
    #[must_use]
    pub fn provide(self) -> Self {
        provide_context(self);
        self
    }

    /// Every agent, in the order of the configuration (tracked).
    #[must_use]
    pub fn list(&self) -> Vec<AgentSummary> {
        self.list.get()
    }

    /// How many agents are starting, ready or busy (tracked).
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.list
            .with(|list| list.iter().filter(|agent| agent.is_active()).count())
    }

    /// How many agents are in the error state (tracked).
    #[must_use]
    pub fn error_count(&self) -> usize {
        self.list.with(|list| {
            list.iter()
                .filter(|agent| agent.status == AgentStatus::Error)
                .count()
        })
    }

    /// The state of `agent` (tracked); `None` for an unknown agent.
    #[must_use]
    pub fn status(&self, agent: &str) -> Option<AgentStatus> {
        self.list.with(|list| {
            list.iter()
                .find(|each| each.name == agent)
                .map(|each| each.status)
        })
    }

    /// Why `agent` is in the error state (tracked); `None` otherwise.
    #[must_use]
    pub fn error(&self, agent: &str) -> Option<String> {
        self.list.with(|list| {
            list.iter()
                .find(|each| each.name == agent)
                .and_then(|each| each.error.clone())
        })
    }

    /// The step a starting `agent` is at (tracked); `None` when it is not starting or has not
    /// said yet.
    #[must_use]
    pub fn step(&self, agent: &str) -> Option<StartStep> {
        self.steps.with(|steps| steps.get(agent).copied())
    }

    /// Whether `agent` runs with a definition the configuration has changed since (tracked):
    /// "restart to apply changes", until it is restarted or stopped.
    #[must_use]
    pub fn is_outdated(&self, agent: &str) -> bool {
        self.outdated.with(|outdated| outdated.contains(agent))
    }

    /// The agent whose direct conversation was asked for (tracked): set when a person clicks an
    /// agent in the Agents panel. The conversation view reads it to show that conversation, and
    /// clears it ([`Agents::close_direct`]) when it shows something else, such as a channel.
    #[must_use]
    pub fn direct(&self) -> Option<String> {
        self.direct.get()
    }

    /// Asks for the direct conversation with `agent`. Asking again for the same agent notifies
    /// the readers again.
    pub fn open_direct(&self, agent: &str) {
        self.direct.set(Some(agent.to_owned()));
    }

    /// No direct conversation is shown any more.
    pub fn close_direct(&self) {
        self.direct.set(None);
    }

    /// The agent whose view (its folder, its terminals) was asked for (tracked), for the agent
    /// view to read and clear ([`Agents::close_agent_view`]).
    #[must_use]
    pub fn agent_view(&self) -> Option<String> {
        self.agent_view.get()
    }

    /// Asks for the view of `agent`.
    pub fn open_agent_view(&self, agent: &str) {
        self.agent_view.set(Some(agent.to_owned()));
    }

    /// No agent view is shown any more.
    pub fn close_agent_view(&self) {
        self.agent_view.set(None);
    }

    /// Starts `agent` in the background; how it goes arrives as `agent:state`.
    pub fn start(&self, agent: &str) {
        self.service.with_value(|service| service.start(agent));
    }

    /// Stops `agent` in the background.
    pub fn stop(&self, agent: &str) {
        self.service.with_value(|service| service.stop(agent));
    }

    /// Stops then starts `agent` in the background.
    pub fn restart(&self, agent: &str) {
        self.service.with_value(|service| service.restart(agent));
    }

    /// The log shown (tracked).
    #[must_use]
    pub fn shown_log(&self) -> ShownLog {
        self.log.get()
    }

    /// Shows the log of `agent` (none with `None`): its kept lines now, its new lines as they
    /// arrive, for as long as the returned watch is held.
    #[must_use]
    pub fn watch_log(&self, agent: Option<&str>) -> Option<LogWatching> {
        let watching =
            agent.and_then(|name| self.service.with_value(|service| service.watch_log(name)));
        let backlog = watching.as_ref().map_or(&[][..], LogWatching::backlog);
        self.log
            .update(|log| *log = ShownLog::of(agent.map(str::to_owned), backlog, log.next));
        watching
    }

    /// Writes what the events say: a change of state, a line of the log shown, a new
    /// configuration (`config:changed` reloads the list from the service and marks the running
    /// agents to restart). An agent the list does not know reloads the list too.
    pub fn apply(&self, events: &[CoreEvent]) {
        for event in events {
            match event {
                CoreEvent::AgentState(state) => self.change_state(state),
                CoreEvent::AgentLog(line) => self.add_line(line),
                CoreEvent::AgentProgress(progress) => self.change_step(progress),
                CoreEvent::ConfigChanged(changed) => self.change_config(changed),
                _ => {}
            }
        }
    }

    fn change_config(&self, changed: &ConfigChanged) {
        self.list
            .set(self.service.with_value(|service| service.agents()));
        if !changed.restart_to_apply.is_empty() {
            self.outdated.update(|outdated| {
                outdated.extend(changed.restart_to_apply.iter().cloned());
            });
        }
    }

    fn change_step(&self, progress: &AgentProgress) {
        self.steps.update(|steps| {
            steps.insert(progress.agent.clone(), progress.step);
        });
    }

    fn change_state(&self, state: &AgentState) {
        // A new process takes the definition in force: nothing left to restart.
        let restarted = matches!(
            state.status,
            AgentStatus::Starting | AgentStatus::Stopped | AgentStatus::Error
        );
        if restarted
            && self
                .outdated
                .with_untracked(|outdated| outdated.contains(&state.agent))
        {
            self.outdated.update(|outdated| {
                outdated.remove(&state.agent);
            });
        }
        if state.status != AgentStatus::Starting {
            let known = self
                .steps
                .with_untracked(|steps| steps.contains_key(&state.agent));
            if known {
                self.steps.update(|steps| {
                    steps.remove(&state.agent);
                });
            }
        }
        let known = self
            .list
            .with_untracked(|list| list.iter().any(|agent| agent.name == state.agent));
        if !known {
            self.list
                .set(self.service.with_value(|service| service.agents()));
            return;
        }
        self.list.update(|list| {
            for agent in list.iter_mut().filter(|agent| agent.name == state.agent) {
                agent.status = state.status;
                agent.error.clone_from(&state.error);
            }
        });
    }

    fn add_line(&self, line: &AgentLog) {
        let shown = self
            .log
            .with_untracked(|log| log.agent.as_deref() == Some(line.agent.as_str()));
        if shown {
            self.log.update(|log| log.push(line.line.clone()));
        }
    }
}

/// The agents provided above the current scope, if any.
#[must_use]
pub fn use_agents() -> Option<Agents> {
    use_context::<Agents>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shown_log_keeps_the_last_lines_numbered_in_order() {
        let mut log = ShownLog::of(Some("alice".into()), &["one".into(), "two".into()], 0);
        for index in 0..LOG_LINES {
            log.push(format!("line {index}"));
        }
        assert_eq!(log.lines.len(), LOG_LINES);
        assert_eq!(log.lines[0].text, "line 0");
        assert_eq!(log.lines[0].number, 2);
        let last = log.lines.last().expect("lines");
        assert_eq!(last.text, format!("line {}", LOG_LINES - 1));
    }
}

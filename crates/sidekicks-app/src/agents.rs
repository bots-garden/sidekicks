// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The agents, as the interface shows them: their list with their state, and their logs.
//!
//! The interface holds an [`AgentService`]: the application gives it a [`ManagerAgents`] (over
//! the agent manager of `sidekicks-agents`), the interface tests give it a fake. The changes of
//! state and the log lines arrive on the event bus (`agent:state`, `agent:log`), not through the
//! service.

use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::sync::{Mutex, PoisonError};

use sidekicks_agents::{Launcher, Manager, Spawn};
use sidekicks_config::Agent;
use sidekicks_events::AgentStatus;

/// An agent as the interface lists it: who it is (from the configuration) and its state (from
/// the manager).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentSummary {
    /// The name used with `@name`; unique.
    pub name: String,
    /// The name shown.
    pub title: String,
    /// An emoji, a letter or `logo:<name>`, as the configuration writes it.
    pub icon: Option<String>,
    /// One sentence about the agent.
    pub description: Option<String>,
    /// Its state.
    pub status: AgentStatus,
    /// Why it is in the error state; `None` otherwise.
    pub error: Option<String>,
}

impl AgentSummary {
    /// A stopped agent whose title is its name, for tests and examples.
    ///
    /// ```
    /// use sidekicks_app::agents::AgentSummary;
    /// use sidekicks_app::events::AgentStatus;
    ///
    /// let alice = AgentSummary::new("alice");
    /// assert_eq!((alice.title.as_str(), alice.status), ("alice", AgentStatus::Stopped));
    /// ```
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            title: name.clone(),
            name,
            icon: None,
            description: None,
            status: AgentStatus::Stopped,
            error: None,
        }
    }

    /// Whether the agent counts as running: starting, ready or busy (what the limit of running
    /// agents counts, and what the status bar shows).
    ///
    /// ```
    /// use sidekicks_app::agents::AgentSummary;
    /// use sidekicks_app::events::AgentStatus;
    ///
    /// let mut alice = AgentSummary::new("alice");
    /// assert!(!alice.is_active());
    /// alice.status = AgentStatus::Busy;
    /// assert!(alice.is_active());
    /// ```
    #[must_use]
    pub fn is_active(&self) -> bool {
        matches!(
            self.status,
            AgentStatus::Starting | AgentStatus::Ready | AgentStatus::Busy
        )
    }
}

/// A log being watched: the lines kept when the watch began, and the watch itself. While it is
/// held, the agent's new lines are emitted as `agent:log`; dropping it stops them.
pub struct LogWatching {
    backlog: Vec<String>,
    _watch: Box<dyn Any + Send>,
}

impl LogWatching {
    /// A watch whose new lines stop when `watch` is dropped.
    ///
    /// ```
    /// use sidekicks_app::agents::LogWatching;
    ///
    /// let watching = LogWatching::new(vec!["started".to_owned()], ());
    /// assert_eq!(watching.backlog(), ["started"]);
    /// ```
    pub fn new(backlog: Vec<String>, watch: impl Any + Send) -> Self {
        Self {
            backlog,
            _watch: Box::new(watch),
        }
    }

    /// The lines kept when the watch began, oldest first.
    #[must_use]
    pub fn backlog(&self) -> &[String] {
        &self.backlog
    }
}

impl fmt::Debug for LogWatching {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LogWatching")
            .field("backlog", &self.backlog.len())
            .finish_non_exhaustive()
    }
}

/// What the interface asks about the agents.
pub trait AgentService: Send + Sync {
    /// Every agent, in the order of the configuration.
    fn agents(&self) -> Vec<AgentSummary>;

    /// Starts watching the log of `agent`; `None` when there is no such agent.
    fn watch_log(&self, agent: &str) -> Option<LogWatching>;

    /// Starts `agent` in the background; how it goes arrives as `agent:state` (a failed start
    /// puts it in the error state, with the reason).
    fn start(&self, agent: &str);

    /// Stops `agent` in the background.
    fn stop(&self, agent: &str);

    /// Stops then starts `agent` in the background.
    fn restart(&self, agent: &str);
}

/// The [`AgentService`] of the application: the agent manager, and the titles and icons of the
/// configuration.
pub struct ManagerAgents<L: Launcher> {
    manager: Manager<L>,
    details: Mutex<HashMap<String, Details>>,
    spawn: Spawn,
}

/// What the configuration says about an agent, beyond its name.
#[derive(Clone, Debug)]
struct Details {
    title: String,
    icon: Option<String>,
    description: Option<String>,
}

impl<L: Launcher> ManagerAgents<L> {
    /// The agents of `manager`, described by `definitions` (the configuration's agents); the
    /// starts and stops asked by the interface run on `spawn`.
    #[must_use]
    pub fn new(manager: Manager<L>, definitions: &[Agent], spawn: Spawn) -> Self {
        Self {
            manager,
            details: Mutex::new(details_of(definitions)),
            spawn,
        }
    }

    /// Takes the titles, icons and descriptions of `definitions` (a new configuration).
    pub fn describe(&self, definitions: &[Agent]) {
        *self.details.lock().unwrap_or_else(PoisonError::into_inner) = details_of(definitions);
    }

    /// Runs `action` on the manager and `agent`, in the background. Its error is not returned:
    /// the agent's state says what happened.
    fn in_background<F>(&self, agent: &str, action: impl FnOnce(Manager<L>, String) -> F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        (self.spawn)(Box::pin(action(self.manager.clone(), agent.to_owned())));
    }

    /// The manager, for what the interface does not do through this service.
    #[must_use]
    pub fn manager(&self) -> &Manager<L> {
        &self.manager
    }
}

/// What the configuration says about each agent, by name.
fn details_of(definitions: &[Agent]) -> HashMap<String, Details> {
    definitions
        .iter()
        .map(|agent| {
            let details = Details {
                title: agent.title.clone(),
                icon: agent.icon.clone(),
                description: agent.description.clone(),
            };
            (agent.name.clone(), details)
        })
        .collect()
}

impl<L: Launcher> AgentService for ManagerAgents<L> {
    fn agents(&self) -> Vec<AgentSummary> {
        let details = self.details.lock().unwrap_or_else(PoisonError::into_inner);
        self.manager
            .agents()
            .into_iter()
            .map(|view| {
                let details = details.get(&view.name);
                AgentSummary {
                    title: details.map_or_else(|| view.name.clone(), |d| d.title.clone()),
                    icon: details.and_then(|d| d.icon.clone()),
                    description: details.and_then(|d| d.description.clone()),
                    name: view.name,
                    status: view.status,
                    error: view.error,
                }
            })
            .collect()
    }

    fn watch_log(&self, agent: &str) -> Option<LogWatching> {
        let watch = self.manager.watch_log(agent).ok()?;
        Some(LogWatching::new(watch.backlog().to_vec(), watch))
    }

    fn start(&self, agent: &str) {
        self.in_background(agent, |manager, agent| async move {
            let _ = manager.start(&agent).await;
        });
    }

    fn stop(&self, agent: &str) {
        self.in_background(agent, |manager, agent| async move {
            let _ = manager.stop(&agent).await;
        });
    }

    fn restart(&self, agent: &str) {
        self.in_background(agent, |manager, agent| async move {
            let _ = manager.restart(&agent).await;
        });
    }
}

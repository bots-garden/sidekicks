// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The application put together: the configuration in use and the agent manager that follows it
//! (Go: `Core`).
//!
//! [`Application::start`] loads and watches the configuration, creates the agent manager from
//! it and keeps the two in step:
//!
//! - an agent is started with the `PATH` of the [`Environment`] (the login shell's, issue #46)
//!   unless its `env` sets one;
//! - a reload (a save here, an edit elsewhere) reconfigures the manager before `config:changed`
//!   is emitted, and an agent running when its definition changes is reported in
//!   `restartToApply` (the manager is the running probe of the [`ConfigService`]);
//! - opening another configuration stops every agent of the previous one first;
//! - [`Application::shutdown`] stops every agent, in the order of ADR 0006.
//!
//! The application never builds a runtime: its background work runs on the [`Spawn`] it is given
//! (ADR 0006).

use std::ffi::OsStr;
use std::sync::Arc;

use sidekicks_acp::{
    ClientHandler, PendingAnswer, PermissionAnswer, PermissionRequest, SessionId, Update,
};
pub use sidekicks_agents::{AcpLauncher, Spawn};
use sidekicks_agents::{Launcher, Manager, Options};
use sidekicks_config::Agent;
use sidekicks_events::{AgentStatus, CoreEvent, Emitter};

use crate::agents::ManagerAgents;
use crate::config::{
    Applied, Config, ConfigOptions, ConfigService, Environment, Location, PreferencesStore,
};

/// What the application runs on: how agents start, where the events go, where background work
/// runs.
pub struct Wiring<L: Launcher> {
    /// Starts the agents: [`acp_launcher`] in the application, a fake in tests.
    pub launcher: L,
    /// Receives `config:changed` and the agents' events.
    pub emitter: Arc<dyn Emitter<CoreEvent>>,
    /// Runs the background work (starts, stops, the idle sweep).
    pub spawn: Spawn,
}

/// The configuration in use and its agents.
///
/// ```no_run
/// # async fn run(location: sidekicks_app::config::Location) {
/// use std::sync::Arc;
/// use sidekicks_app::application::{Application, Wiring, acp_launcher};
/// use sidekicks_app::config::Environment;
/// use sidekicks_app::events::{channel, CoreEvent};
///
/// let spawn: sidekicks_app::application::Spawn = Arc::new(|task| { tokio::spawn(task); });
/// let (emitter, _receiver) = channel::<CoreEvent>();
/// let wiring = Wiring { launcher: acp_launcher(spawn.clone()), emitter: Arc::new(emitter), spawn };
/// let environment = Environment::from_system().with_login_path();
/// let application = Application::start(location, environment, None, wiring);
/// // … the interface uses `application.config()` and `application.agents()` …
/// application.shutdown().await;
/// # }
/// ```
pub struct Application<L: Launcher> {
    config: Arc<ConfigService>,
    agents: Arc<ManagerAgents<L>>,
}

impl<L: Launcher> Application<L> {
    /// Loads the configuration at `location` (remembering the files opened in `preferences`),
    /// watches it, and creates the agent manager from it; nothing is started yet.
    pub fn start(
        location: Location,
        environment: Environment,
        preferences: Option<PreferencesStore>,
        wiring: Wiring<L>,
    ) -> Self {
        let Wiring {
            launcher,
            emitter,
            spawn,
        } = wiring;
        let manager = Manager::new(
            &[],
            Options::default(),
            launcher,
            emitter.clone(),
            spawn.clone(),
        );
        let agents = Arc::new(ManagerAgents::new(manager.clone(), &[], spawn.clone()));
        let follower = Follower {
            agents: agents.clone(),
            path: environment
                .path
                .as_deref()
                .and_then(OsStr::to_str)
                .map(str::to_owned),
        };
        let initial = follower.clone();
        let options = ConfigOptions {
            preferences,
            running: Some(running_probe(manager.clone())),
            on_apply: Some(Box::new(move |applied| follower.follow(applied))),
        };
        let config = ConfigService::new(location, environment, emitter, options);
        if let Some(loaded) = config.config() {
            initial.take(&loaded);
        }
        // Not watched: the file is still read at each launch and by Revert.
        let _ = config.watch();
        spawn(Box::pin(async move { manager.run_idle_stop().await }));
        Self { config, agents }
    }

    /// The configuration in use, for the Settings panel.
    #[must_use]
    pub fn config(&self) -> &Arc<ConfigService> {
        &self.config
    }

    /// The agents, for the Agents and Logs panels and the status bar.
    #[must_use]
    pub fn agents(&self) -> Arc<ManagerAgents<L>> {
        self.agents.clone()
    }

    /// The agent manager.
    #[must_use]
    pub fn manager(&self) -> &Manager<L> {
        self.agents.manager()
    }

    /// Stops every agent before the application quits (ADR 0006): turns cancelled, processes
    /// ended (killed after the grace period), each `afterStop` run.
    pub async fn shutdown(&self) {
        self.manager().shutdown().await;
    }
}

/// Keeps the manager and the agents' descriptions in step with the configuration.
struct Follower<L: Launcher> {
    agents: Arc<ManagerAgents<L>>,
    /// The `PATH` agents start with, unless their `env` sets one.
    path: Option<String>,
}

impl<L: Launcher> Clone for Follower<L> {
    fn clone(&self) -> Self {
        Self {
            agents: self.agents.clone(),
            path: self.path.clone(),
        }
    }
}

impl<L: Launcher> Follower<L> {
    fn follow(&self, applied: Applied<'_>) {
        match applied {
            Applied::Reloaded(config) | Applied::Opened(Some(config)) => {
                if matches!(applied, Applied::Opened(_)) {
                    self.agents.manager().stop_all();
                }
                self.take(config);
            }
            Applied::Opened(None) => {
                self.agents.manager().stop_all();
                self.agents.manager().reconfigure(&[], Options::default());
                self.agents.describe(&[]);
            }
        }
    }

    fn take(&self, config: &Config) {
        let agents = with_path(&config.agents, self.path.as_deref());
        self.agents
            .manager()
            .reconfigure(&agents, Options::from_config(config));
        self.agents.describe(&config.agents);
    }
}

/// Whether an agent of `manager` runs: starting, ready or busy (it was started with the
/// definition it had then).
fn running_probe<L: Launcher>(manager: Manager<L>) -> Box<dyn Fn(&str) -> bool + Send + Sync> {
    Box::new(move |name| {
        manager.agents().iter().any(|agent| {
            agent.name == name
                && matches!(
                    agent.status,
                    AgentStatus::Starting | AgentStatus::Ready | AgentStatus::Busy
                )
        })
    })
}

/// `agents`, each with `PATH` set to `path` unless its `env` sets one.
///
/// ```
/// use std::path::Path;
/// use sidekicks_app::application::with_path;
/// use sidekicks_app::config::{Config, Environment};
///
/// let text = "version: 1\nagents:\n  - {name: a, command: sbx}\n  - {name: b, command: sbx, env: {PATH: /mine}}\n";
/// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
/// let agents = with_path(&config.agents, Some("/opt/homebrew/bin:/usr/bin"));
/// assert_eq!(agents[0].env["PATH"], "/opt/homebrew/bin:/usr/bin");
/// assert_eq!(agents[1].env["PATH"], "/mine");
/// # Ok::<(), sidekicks_app::config::ConfigError>(())
/// ```
#[must_use]
pub fn with_path(agents: &[Agent], path: Option<&str>) -> Vec<Agent> {
    agents
        .iter()
        .cloned()
        .map(|mut agent| {
            if let Some(path) = path {
                agent
                    .env
                    .entry("PATH".to_owned())
                    .or_insert_with(|| path.to_owned());
            }
            agent
        })
        .collect()
}

/// The launcher of the application: each agent's command, spoken to with ACP. Until the channels
/// route the agents' answers (#68), what an agent reports outside a conversation is dropped and
/// its permission requests are refused.
#[must_use]
pub fn acp_launcher(spawn: Spawn) -> AcpLauncher {
    AcpLauncher::new(spawn, |_agent| -> Arc<dyn ClientHandler> {
        Arc::new(Unrouted)
    })
}

/// The handler of an agent no conversation listens to.
struct Unrouted;

impl ClientHandler for Unrouted {
    fn update(&self, _session: &SessionId, _update: Update) {}

    fn request_permission(&self, _request: PermissionRequest) -> PendingAnswer {
        Box::pin(async { PermissionAnswer::Cancelled })
    }
}

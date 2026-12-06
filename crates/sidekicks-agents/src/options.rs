// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Options`]: the limits and delays of the manager.

use std::time::Duration;

use sidekicks_config::{Config, Language};

/// How long a stopping agent has to end before it is killed (Go: 5 s).
pub const STOP_GRACE: Duration = Duration::from_secs(5);
/// How long a start may take, `initialize` included (Go: 30 s).
pub const START_TIMEOUT: Duration = Duration::from_secs(30);
/// How long an `afterStop` command may run (Go: 30 s).
pub const AFTER_STOP_TIMEOUT: Duration = Duration::from_secs(30);
/// How often [`Manager::run_idle_stop`](crate::Manager::run_idle_stop) looks for idle agents
/// (Go: 30 s).
pub const IDLE_SWEEP: Duration = Duration::from_secs(30);
/// How many lines of its log are kept per agent (Go: 200).
pub const LOG_LINES: usize = 200;

/// The limits and delays of a [`Manager`](crate::Manager).
///
/// ```
/// use std::path::Path;
/// use std::time::Duration;
/// use sidekicks_agents::Options;
/// use sidekicks_config::{Config, Environment};
///
/// let text = "version: 1\nlimits: {maxRunningAgents: 3, stopIdleAgentsAfter: 1m}\nagents: []\n";
/// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
/// let options = Options::from_config(&config);
/// assert_eq!(options.max_running_agents, 3);
/// assert_eq!(options.stop_idle_agents_after, Duration::from_secs(60));
/// # Ok::<(), sidekicks_config::ConfigError>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// How many agents may run at once (`limits.maxRunningAgents`); at least 1.
    pub max_running_agents: usize,
    /// An agent unused for this long is stopped (`limits.stopIdleAgentsAfter`);
    /// [`Duration::ZERO`] never stops one.
    pub stop_idle_agents_after: Duration,
    /// See [`STOP_GRACE`].
    pub grace: Duration,
    /// See [`START_TIMEOUT`].
    pub start_timeout: Duration,
    /// See [`AFTER_STOP_TIMEOUT`].
    pub after_stop_timeout: Duration,
    /// The language of the messages of the error states (`ui.language`).
    pub language: Language,
}

impl Default for Options {
    /// The defaults of the configuration and of the Go version.
    ///
    /// ```
    /// assert_eq!(sidekicks_agents::Options::default().max_running_agents, 2);
    /// ```
    fn default() -> Self {
        let limits = sidekicks_config::Limits::default();
        Self {
            max_running_agents: usize::try_from(limits.max_running_agents).unwrap_or(1),
            stop_idle_agents_after: limits.stop_idle_agents_after,
            grace: STOP_GRACE,
            start_timeout: START_TIMEOUT,
            after_stop_timeout: AFTER_STOP_TIMEOUT,
            language: Language::default(),
        }
    }
}

impl Options {
    /// The options of `config`: its limits and its language, the default delays.
    #[must_use]
    pub fn from_config(config: &Config) -> Self {
        Self {
            max_running_agents: usize::try_from(config.limits.max_running_agents)
                .unwrap_or(usize::MAX)
                .max(1),
            stop_idle_agents_after: config.limits.stop_idle_agents_after,
            language: config.ui.language,
            ..Self::default()
        }
    }
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! A loaded configuration: defaults applied, paths absolute (Go: `config.Config`).
//!
//! The sections without paths (`ui`, `limits`, `agentTools`, `channels`) are read straight into
//! these types, strictly; the agents go through the file model of `raw.rs` first, because their
//! paths are resolved against the folder of the file.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::problem::Problem;

/// `ui.theme` when the file does not say.
pub const DEFAULT_THEME: Theme = Theme::System;
/// `ui.language` when the file does not say.
pub const DEFAULT_LANGUAGE: Language = Language::En;
/// `limits.maxRunningAgents` when the file does not say.
pub const DEFAULT_MAX_RUNNING_AGENTS: u32 = 2;
/// `limits.stopIdleAgentsAfter` when the file does not say: ten minutes.
pub const DEFAULT_STOP_IDLE_AGENTS_AFTER: Duration = Duration::from_mins(10);
/// `limits.maxAgentHandoffs` when the file does not say.
pub const DEFAULT_MAX_AGENT_HANDOFFS: u32 = 3;
/// `agentsFolder` when the file does not say, before `~` is resolved.
pub const DEFAULT_AGENTS_FOLDER: &str = "~/Documents/Sidekicks-Agents";

/// A configuration file, loaded and ready to use.
///
/// Built by [`Config::load`] or [`Config::parse`]. It keeps the text it was read from
/// ([`Config::source`]): saving writes that text, never a re-encoding of this value, so an entry
/// Sidekicks does not run (an unsupported runtime) stays exactly as it was written.
///
/// ```
/// use std::path::Path;
/// use sidekicks_config::{Config, Environment, Theme};
///
/// let text = "version: 1\nagents:\n  - name: alice\n    command: mm\n";
/// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
/// assert_eq!(config.ui.theme, Theme::System);
/// assert_eq!(config.agent("alice").unwrap().title, "alice");
/// assert_eq!(config.source(), text);
/// # Ok::<(), sidekicks_config::ConfigError>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// The absolute path of the file.
    pub path: PathBuf,
    /// The format version; only `1` exists.
    pub version: u32,
    /// Interface preferences.
    pub ui: Ui,
    /// Resource limits.
    pub limits: Limits,
    /// The tools Sidekicks offers the agents that can discover them.
    pub agent_tools: AgentTools,
    /// Where the assistants that create agents make one folder per agent (absolute).
    pub agents_folder: PathBuf,
    /// The agents, in the order of the file, supported or not.
    pub agents: Vec<Agent>,
    /// The channels created at startup when they do not exist yet.
    pub channels: Vec<Channel>,
    /// What does not prevent using the configuration (an unsupported runtime, a program not
    /// found…), in the order of the file; write them with [`Problem::describe`].
    pub warnings: Vec<Problem>,
    pub(crate) source: String,
}

impl Config {
    /// The agent called `name`.
    ///
    /// ```
    /// # use std::path::Path;
    /// # use sidekicks_config::{Config, Environment};
    /// let text = "version: 1\nagents:\n  - name: alice\n    command: mm\n";
    /// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
    /// assert!(config.agent("alice").is_some());
    /// assert!(config.agent("bob").is_none());
    /// # Ok::<(), sidekicks_config::ConfigError>(())
    /// ```
    #[must_use]
    pub fn agent(&self, name: &str) -> Option<&Agent> {
        self.agents.iter().find(|agent| agent.name == name)
    }

    /// The text the configuration was read from, byte for byte.
    ///
    /// ```
    /// # use std::path::Path;
    /// # use sidekicks_config::{Config, Environment};
    /// let text = "# my agents\nversion: 1\nagents: []\n";
    /// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
    /// assert_eq!(config.source(), text);
    /// # Ok::<(), sidekicks_config::ConfigError>(())
    /// ```
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The folder of the file, against which relative paths are resolved.
    ///
    /// ```
    /// # use std::path::Path;
    /// # use sidekicks_config::{Config, Environment};
    /// let text = "version: 1\nagents: []\n";
    /// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
    /// assert_eq!(config.folder(), Path::new("/team"));
    /// # Ok::<(), sidekicks_config::ConfigError>(())
    /// ```
    #[must_use]
    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(&self.path)
    }
}

/// Interface preferences (`ui`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Ui {
    /// The colour theme.
    pub theme: Theme,
    /// The language of the interface and of the configuration messages.
    pub language: Language,
}

/// The colour theme (`ui.theme`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    /// Follows the operating system.
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

/// The language of the interface (`ui.language`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    /// English, the default.
    #[default]
    En,
    /// French.
    Fr,
}

impl Language {
    /// The code written in the file: `en` or `fr`.
    ///
    /// ```
    /// assert_eq!(sidekicks_config::Language::Fr.code(), "fr");
    /// ```
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Fr => "fr",
        }
    }

    /// The language whose code is `code`, if Sidekicks speaks it.
    ///
    /// ```
    /// use sidekicks_config::Language;
    ///
    /// assert_eq!(Language::from_code("fr"), Some(Language::Fr));
    /// assert_eq!(Language::from_code("de"), None);
    /// ```
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "en" => Some(Self::En),
            "fr" => Some(Self::Fr),
            _ => None,
        }
    }
}

/// Resource limits (`limits`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct Limits {
    /// How many agents may run at the same time.
    pub max_running_agents: u32,
    /// An agent unused for this long is stopped; [`Duration::ZERO`] never stops it.
    #[serde(deserialize_with = "crate::raw::idle_duration")]
    pub stop_idle_agents_after: Duration,
    /// How many times one message may be handed from agent to agent in a channel; `0` turns it
    /// off.
    pub max_agent_handoffs: u32,
}

impl Default for Limits {
    /// The documented defaults: 2 agents, 10 minutes, 3 hand-offs.
    ///
    /// ```
    /// let limits = sidekicks_config::Limits::default();
    /// assert_eq!(limits.max_running_agents, 2);
    /// ```
    fn default() -> Self {
        Self {
            max_running_agents: DEFAULT_MAX_RUNNING_AGENTS,
            stop_idle_agents_after: DEFAULT_STOP_IDLE_AGENTS_AFTER,
            max_agent_handoffs: DEFAULT_MAX_AGENT_HANDOFFS,
        }
    }
}

/// The tools Sidekicks offers the agents that can discover them (`agentTools`).
///
/// Only mini-me discovers them today; the keys are read so that a Go-era file loads, and they
/// have no effect until the client tools exist (epic #118).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AgentTools {
    /// `false`: no tool is offered.
    pub enabled: bool,
    /// Only these tools are offered; `None` offers them all.
    pub offer: Option<Vec<String>>,
}

impl Default for AgentTools {
    /// Every tool offered.
    ///
    /// ```
    /// assert!(sidekicks_config::AgentTools::default().offers("list_agents"));
    /// ```
    fn default() -> Self {
        Self {
            enabled: true,
            offer: None,
        }
    }
}

impl AgentTools {
    /// Whether the tool called `name` is offered.
    ///
    /// ```
    /// use sidekicks_config::AgentTools;
    ///
    /// let some = AgentTools { enabled: true, offer: Some(vec!["list_agents".into()]) };
    /// assert!(some.offers("list_agents"));
    /// assert!(!some.offers("search_messages"));
    /// assert!(!AgentTools { enabled: false, offer: None }.offers("list_agents"));
    /// ```
    #[must_use]
    pub fn offers(&self, name: &str) -> bool {
        self.enabled
            && self
                .offer
                .as_ref()
                .is_none_or(|offer| offer.iter().any(|tool| tool == name))
    }
}

/// An agent of the configuration (`agents[]`), supported or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    /// The name used with `@name`; unique.
    pub name: String,
    /// The name shown; the `name` when the file does not say.
    pub title: String,
    /// An emoji, a letter or `logo:<name>`.
    pub icon: Option<String>,
    /// One sentence shown in the `@` list.
    pub description: Option<String>,
    /// The program serving ACP on stdio: a bare name looked up in `PATH`, or an absolute path.
    pub command: PathBuf,
    /// Its arguments, as written.
    pub args: Vec<String>,
    /// Extra environment variables.
    pub env: BTreeMap<String, String>,
    /// The command run each time the agent's process ends.
    pub after_stop: Option<CommandLine>,
    /// The agent's folder (absolute); the folder of the file when the file does not say.
    pub workspace: PathBuf,
    /// Files of the folder the interface may neither change nor remove, as written.
    pub protect: Vec<String>,
    /// Where the agent runs.
    pub runtime: Runtime,
}

impl Agent {
    /// Whether Sidekicks runs this agent: only agents in an `sbx` sandbox are (decided
    /// 2026-12-04). The others load, are kept as written, and are shown in the error state.
    ///
    /// ```
    /// # use std::path::Path;
    /// # use sidekicks_config::{Config, Environment};
    /// let text = "version: 1\nagents:\n  - name: old\n    command: mm\n  - name: boxed\n    command: sbx\n    runtime: {type: sbx, sandbox: boxed}\n";
    /// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
    /// assert!(!config.agent("old").unwrap().is_supported()); // no runtime: local
    /// assert!(config.agent("boxed").unwrap().is_supported());
    /// # Ok::<(), sidekicks_config::ConfigError>(())
    /// ```
    #[must_use]
    pub fn is_supported(&self) -> bool {
        self.runtime.kind == RuntimeKind::Sbx
    }
}

/// A program and its arguments (`afterStop`, the `lifecycle` commands).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandLine {
    /// The program: a bare name looked up in `PATH`, or an absolute path.
    pub program: PathBuf,
    /// Its arguments, as written.
    pub args: Vec<String>,
}

/// Where an agent runs (`runtime`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Runtime {
    /// The kind of runtime; `local` when the file has no `runtime`.
    pub kind: RuntimeKind,
    /// The Docker container (`container` runtime).
    pub container: Option<String>,
    /// The sbx sandbox (`sbx` runtime).
    pub sandbox: Option<String>,
    /// The workspace path inside the container or the sandbox.
    pub workspace_path: Option<String>,
    /// The commands that manage the container or the sandbox.
    pub lifecycle: Lifecycle,
}

/// The kinds of runtime the format knows (`runtime.type`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeKind {
    /// On this computer; the Go default when `runtime` is absent. Not supported.
    #[default]
    Local,
    /// In a Docker container. Not supported.
    Container,
    /// In an sbx sandbox: the only supported runtime.
    Sbx,
}

impl RuntimeKind {
    /// The name written in the file.
    ///
    /// ```
    /// assert_eq!(sidekicks_config::RuntimeKind::Sbx.as_str(), "sbx");
    /// ```
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Container => "container",
            Self::Sbx => "sbx",
        }
    }
}

impl fmt::Display for RuntimeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The commands that manage an agent's sandbox (`runtime.lifecycle`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lifecycle {
    /// The folder the commands run in (absolute); the agent's workspace when the file does not
    /// say.
    pub folder: PathBuf,
    /// Creates the sandbox.
    pub create: Option<CommandLine>,
    /// Stops it.
    pub stop: Option<CommandLine>,
    /// Removes it.
    pub remove: Option<CommandLine>,
}

impl Lifecycle {
    /// Whether no command is set.
    ///
    /// ```
    /// use sidekicks_config::Lifecycle;
    ///
    /// let none = Lifecycle { folder: "/a".into(), create: None, stop: None, remove: None };
    /// assert!(none.is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.create.is_none() && self.stop.is_none() && self.remove.is_none()
    }
}

/// A channel declared in the file (`channels[]`).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Channel {
    /// Shown as `#name`; unique.
    pub name: String,
    /// Shown when hovering the channel's name.
    pub description: Option<String>,
    /// The agents invited when the channel is created.
    #[serde(default)]
    pub agents: Vec<String>,
}

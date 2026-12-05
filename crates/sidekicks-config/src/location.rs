// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Which configuration file to use, and the default one (Go: `locate.go`, `default.go`).

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::environment::Environment;
use crate::load::write_atomically;
use crate::paths::{clean, expand_home};

/// Where the configuration path came from, in order of precedence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    /// The `--config <path>` flag.
    Flag,
    /// The `SIDEKICKS_CONFIG` variable.
    Environment,
    /// The file last opened from the application, kept in the preferences.
    LastOpened,
    /// `<user config dir>/sidekicks/config.yaml`.
    Default,
}

impl Source {
    /// The name the Go version gives it: `flag`, `environment`, `last-opened`, `default`.
    ///
    /// ```
    /// assert_eq!(sidekicks_config::Source::LastOpened.as_str(), "last-opened");
    /// ```
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Flag => "flag",
            Self::Environment => "environment",
            Self::LastOpened => "last-opened",
            Self::Default => "default",
        }
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The configuration file to use, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Location {
    /// The absolute path of the file.
    pub path: PathBuf,
    /// Where the path came from.
    pub source: Source,
}

/// Why no configuration file could be chosen.
#[derive(Debug)]
pub enum LocationError {
    /// No flag, variable or last file, and the machine has no user configuration folder (Go:
    /// `$HOME` and `$XDG_CONFIG_HOME` both unset).
    NoConfigFolder,
    /// A relative path could not be made absolute: the current folder cannot be read.
    CurrentFolder(io::Error),
}

impl fmt::Display for LocationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoConfigFolder => f.write_str(
                "no configuration file was given and this machine has no user configuration folder",
            ),
            Self::CurrentFolder(error) => write!(f, "the current folder cannot be read: {error}"),
        }
    }
}

impl std::error::Error for LocationError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NoConfigFolder => None,
            Self::CurrentFolder(error) => Some(error),
        }
    }
}

/// Picks the configuration file: the `--config` flag, then the `SIDEKICKS_CONFIG` variable of
/// `environment`, then the file last opened from the application, then the default location
/// ([`default_path`]). An empty value counts as absent. `~` is the home folder, and a relative
/// path is relative to the current folder (it was typed in a shell).
///
/// ```
/// use std::path::Path;
/// use sidekicks_config::{Environment, Source, locate};
///
/// let environment = Environment::default()
///     .with_home("/home/me")
///     .with_config_dir("/home/me/.config")
///     .with_config_variable("~/team/config.yaml");
///
/// let chosen = locate(None, Some(Path::new("/last.yaml")), &environment)?;
/// assert_eq!(chosen.source, Source::Environment);
/// assert_eq!(chosen.path, Path::new("/home/me/team/config.yaml"));
///
/// let chosen = locate(None, None, &Environment::default().with_config_dir("/c"))?;
/// assert_eq!((chosen.path.as_path(), chosen.source), (Path::new("/c/sidekicks/config.yaml"), Source::Default));
/// # Ok::<(), sidekicks_config::LocationError>(())
/// ```
///
/// # Errors
///
/// [`LocationError::NoConfigFolder`] when the default is needed and there is no user
/// configuration folder; [`LocationError::CurrentFolder`] when a relative path cannot be made
/// absolute.
pub fn locate(
    flag: Option<&Path>,
    last_opened: Option<&Path>,
    environment: &Environment,
) -> Result<Location, LocationError> {
    let given = [
        (flag, Source::Flag),
        (environment.config_variable.as_deref(), Source::Environment),
        (last_opened, Source::LastOpened),
    ];
    let chosen = given.into_iter().find_map(|(path, source)| {
        path.filter(|path| !path.as_os_str().is_empty())
            .zip(Some(source))
    });
    match chosen {
        Some((path, source)) => Ok(Location {
            path: absolute(path, environment)?,
            source,
        }),
        None => Ok(Location {
            path: default_path(environment).ok_or(LocationError::NoConfigFolder)?,
            source: Source::Default,
        }),
    }
}

/// `path` with `~` expanded, made absolute against the current folder, and cleaned.
fn absolute(path: &Path, environment: &Environment) -> Result<PathBuf, LocationError> {
    let expanded = match path.to_str() {
        Some(text) => expand_home(text, environment.home.as_deref()),
        None => path.to_path_buf(),
    };
    std::path::absolute(expanded)
        .map(|absolute| clean(&absolute))
        .map_err(LocationError::CurrentFolder)
}

/// `<user config dir>/sidekicks/config.yaml`, e.g.
/// `~/Library/Application Support/sidekicks/config.yaml` on macOS; `None` without a user
/// configuration folder.
///
/// ```
/// use std::path::Path;
/// use sidekicks_config::{Environment, default_path};
///
/// let environment = Environment::default().with_config_dir("/home/me/.config");
/// assert_eq!(
///     default_path(&environment).unwrap(),
///     Path::new("/home/me/.config/sidekicks/config.yaml")
/// );
/// ```
#[must_use]
pub fn default_path(environment: &Environment) -> Option<PathBuf> {
    Some(
        environment
            .config_dir
            .as_ref()?
            .join("sidekicks")
            .join("config.yaml"),
    )
}

/// Creates the file at `path` with [`DEFAULT_CONTENT`] when it does not exist, and says whether
/// it did. An existing file is never touched.
///
/// ```
/// use sidekicks_config::{Config, DEFAULT_CONTENT, Environment, ensure_default};
///
/// let folder = std::env::temp_dir().join(format!("sidekicks-doc-default-{}", std::process::id()));
/// let path = folder.join("sidekicks").join("config.yaml");
/// assert!(ensure_default(&path)?);
/// assert!(!ensure_default(&path)?);
/// assert_eq!(std::fs::read_to_string(&path)?, DEFAULT_CONTENT);
/// # std::fs::remove_dir_all(folder)?;
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// # Errors
///
/// The error of reading the folder or of writing the file.
pub fn ensure_default(path: &Path) -> io::Result<bool> {
    match fs::metadata(path) {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            write_atomically(path, DEFAULT_CONTENT.as_bytes()).map(|()| true)
        }
        Err(error) => Err(error),
    }
}

/// The file written when no configuration exists yet. Every key is explained, because the
/// people reading it are not developers. The text of the Go version, with its example agent
/// moved into an sbx sandbox, the only runtime Sidekicks starts.
pub const DEFAULT_CONTENT: &str = r##"# Sidekicks configuration
#
# This file lists the agents you can talk to.
# Edit it in Sidekicks (Settings panel) or with any text editor.
# Documentation: docs/en/reference/configuration.md

# Format version of this file. Do not change it.
version: 1

ui:
  # Theme: system (like the computer), light or dark.
  theme: system
  # Language of the interface: en or fr.
  language: en

limits:
  # How many agents may run at the same time. Each agent uses memory.
  maxRunningAgents: 2
  # An agent unused for this long is stopped to free memory (e.g. 30s, 10m, 1h).
  stopIdleAgentsAfter: 10m

# Tools Sidekicks offers the agents that can use them (mini-me): the memory
# pressure, the channels, the agents, a search in the history of every
# channel. false: no tool. To offer only some, list them under "offer:".
agentTools:
  enabled: true

# Where the "Create a mini-me agent" assistant makes one folder per agent.
# Default: the Sidekicks-Agents folder of your Documents.
# agentsFolder: ~/Documents/Sidekicks-Agents

# The agents: call them in a conversation by clicking their name.
# The simplest way to add one is the "Add an agent" button of Sidekicks.
agents: []
# Or write it yourself. Each agent runs in an sbx sandbox, described by the
# sbxenv.yaml of its folder. An example (remove the "#", and the "[]" above
# while the list is empty):
#   - name: claude                     # the name used with @claude
#     title: Claude                    # the name shown
#     icon: logo:claude
#     description: Writes texts and code
#     command: sbx                     # sbx starts the agent in its sandbox
#     args: [env, exec, -i, /Users/me/agents/claude, --, claude-agent-acp]
#     workspace: /Users/me/agents/claude   # the agent's folder
#     runtime:
#       type: sbx
#       sandbox: claude

# Channels created at startup when they do not exist yet.
channels:
  - name: general
    description: To get started
"##;

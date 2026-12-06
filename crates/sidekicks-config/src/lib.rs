// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The configuration: find, load, validate, edit, save and watch the YAML file, and remember the
//! files opened.
//!
//! The file format is the one of the Go application, unchanged: a Go-era configuration loads as
//! is, and an agent this port does not run (`runtime.type` `local`, the default, or `container`)
//! loads too, flagged by [`Agent::is_supported`]. Saving writes the text as it is
//! ([`save`]), never a re-encoding of the model, so such an entry is kept byte for byte (ADR
//! 0004, CLAUDE.md rule 9). The assistants add and remove agents with [`append_agent`] and
//! [`remove_agent`], which edit the text in place; [`ConfigWatcher`] reloads the file on every
//! save.
//!
//! ```
//! use std::path::Path;
//! use std::time::Duration;
//! use sidekicks_config::{Config, Environment, RuntimeKind};
//!
//! let text = "\
//! version: 1
//! limits:
//!   stopIdleAgentsAfter: 1h30m
//! agents:
//!   - name: claude
//!     command: sbx
//!     args: [env, exec, -i, ., --, claude-agent-acp]
//!     workspace: ~/agents/claude
//!     runtime: {type: sbx, sandbox: claude}
//!   - name: old-local
//!     command: mm
//! ";
//! let environment = Environment::default().with_home("/home/me");
//! let config = Config::parse(text, Path::new("/home/me/team/config.yaml"), &environment)?;
//!
//! assert_eq!(config.limits.stop_idle_agents_after, Duration::from_mins(90));
//! assert_eq!(config.agents[0].workspace, Path::new("/home/me/agents/claude"));
//! assert!(config.agents[0].is_supported());
//! assert_eq!(config.agents[1].runtime.kind, RuntimeKind::Local);
//! assert!(!config.agents[1].is_supported());
//! # Ok::<(), sidekicks_config::ConfigError>(())
//! ```
//!
//! Go reference: `internal/config`. Depends on no other crate of the workspace.

mod catalogue;
mod changes;
mod duration;
mod edit;
mod entry;
mod environment;
mod load;
mod locate;
mod location;
mod login_path;
mod model;
mod paths;
mod preferences;
mod problem;
mod raw;
mod rules;
mod schema;
mod watch;
mod yaml;

pub use duration::{DurationError, parse_duration};
pub use edit::{
    EditError, append_agent, append_agent_to_file, remove_agent, remove_agent_from_file,
};
pub use entry::{AgentEntry, LifecycleEntry, RuntimeEntry};
pub use environment::{ENVIRONMENT_VARIABLE, Environment};
pub use load::save;
pub use location::{
    DEFAULT_CONTENT, Location, LocationError, Source, default_path, ensure_default, locate,
};
pub use login_path::{SHELL_TIMEOUT, login_shell_path, merge_paths, resolve_path};
pub use model::{
    Agent, AgentTools, Channel, CommandLine, Config, DEFAULT_AGENTS_FOLDER, DEFAULT_LANGUAGE,
    DEFAULT_MAX_AGENT_HANDOFFS, DEFAULT_MAX_RUNNING_AGENTS, DEFAULT_STOP_IDLE_AGENTS_AFTER,
    DEFAULT_THEME, Language, Lifecycle, Limits, Runtime, RuntimeKind, Theme, Ui,
};
pub use preferences::{MAX_RECENT, Preferences, PreferencesStore};
pub use problem::{ConfigError, Problem, ProblemKind};
pub use rules::{AGENT_TOOL_NAMES, LOGO_NAMES, LOGO_PREFIX};
pub use schema::SCHEMA;
pub use watch::{ConfigWatcher, Reloaded, WATCH_DELAY};

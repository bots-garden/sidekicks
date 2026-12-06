// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Adding and removing an agent without touching the rest of the file (Go: `AppendAgent`,
//! `RemoveAgent`), on the lossless tree of `yaml-edit` (ADR 0004).
//!
//! Nothing is re-encoded: comments, order, quotes, emoji and the entries of the other agents
//! (unsupported ones included) stay byte for byte. Every result is read again and validated;
//! an edit that would give an invalid file is an error and nothing is written.

use std::fmt;
use std::fs;
use std::path::Path;
use std::str::FromStr;

use yaml_edit::{Document, Mapping, Sequence};

use crate::entry::AgentEntry;
use crate::environment::Environment;
use crate::load::save;
use crate::model::Config;
use crate::problem::ConfigError;

/// The path an edited text is validated against when no file is given (Go: `Parse(updated,
/// "/")`): only the validity matters, not where the paths lead.
const NEUTRAL_PATH: &str = "/config.yaml";

/// Why an agent could not be added or removed.
#[derive(Debug)]
#[non_exhaustive]
pub enum EditError {
    /// The text is not YAML.
    Syntax {
        /// What the YAML reader said, in English.
        detail: String,
    },
    /// The text is YAML, but not a mapping of keys.
    NotAMapping,
    /// `agents` is there but is not a list.
    AgentsNotAList,
    /// No agent has this name.
    UnknownAgent {
        /// The name asked for.
        name: String,
    },
    /// The edited text is not a valid configuration (a duplicate name, a wrong value…), or the
    /// file could not be read or written. Nothing was written.
    Config(ConfigError),
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { detail } => write!(f, "the configuration is not YAML: {detail}"),
            Self::NotAMapping => f.write_str("the configuration is not a YAML mapping"),
            Self::AgentsNotAList => f.write_str("agents is not a list"),
            Self::UnknownAgent { name } => {
                write!(f, "no agent is called {name:?} in the configuration")
            }
            Self::Config(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for EditError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Config(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ConfigError> for EditError {
    fn from(error: ConfigError) -> Self {
        Self::Config(error)
    }
}

/// `content` with `entry` added at the end of `agents`; the rest of the text is unchanged.
///
/// An empty `agents: []` becomes a block list, a missing `agents` is created. The result is
/// validated, so a duplicate name is refused like any other problem.
///
/// ```
/// use sidekicks_config::{AgentEntry, RuntimeEntry, append_agent};
///
/// let content = "version: 1 # mine\nagents: []\n";
/// let entry = AgentEntry {
///     name: "claude".into(),
///     icon: Some("🤖".into()),
///     command: "sbx".into(),
///     runtime: Some(RuntimeEntry::sbx("claude")),
///     ..AgentEntry::default()
/// };
/// let updated = append_agent(content, &entry)?;
/// assert!(updated.starts_with("version: 1 # mine\nagents:\n  - name: claude\n"));
/// assert!(updated.contains("icon: 🤖"));
/// assert!(append_agent(&updated, &entry).is_err(), "a second claude");
/// # Ok::<(), sidekicks_config::EditError>(())
/// ```
///
/// # Errors
///
/// [`EditError`]: the text is not a configuration mapping, or the result is not valid.
pub fn append_agent(content: &str, entry: &AgentEntry) -> Result<String, EditError> {
    let document = parse(content)?;
    let root = document.as_mapping().ok_or(EditError::NotAMapping)?;
    let agents = match root.get_sequence("agents") {
        // `agents: []` is a flow list; a block list reads better once it has entries.
        Some(agents) if !(agents.is_empty() && agents.is_flow_style()) => agents,
        Some(_) => block_list(&root)?,
        None if root.get("agents").is_none() => block_list(&root)?,
        None => return Err(EditError::AgentsNotAList),
    };
    agents.push(entry.to_mapping());
    validated(document.to_string())
}

/// `content` without the agent called `name`: its entry in `agents`, and its name in the
/// `agents` of every channel. The rest of the text is unchanged; the comment written above
/// the removed entry stays (the Go version removed it too). The result is validated.
///
/// ```
/// use sidekicks_config::remove_agent;
///
/// let content = "\
/// version: 1
/// agents:
///   - name: alice
///     command: mm
///   - name: bob
///     command: mm
/// channels:
///   - name: general
///     agents: [alice, bob]   # everybody
/// ";
/// let updated = remove_agent(content, "alice")?;
/// assert!(!updated.contains("name: alice"));
/// assert!(updated.contains("agents: [bob]   # everybody"));
/// assert!(remove_agent(content, "carol").is_err());
/// # Ok::<(), sidekicks_config::EditError>(())
/// ```
///
/// # Errors
///
/// [`EditError::UnknownAgent`] when no agent has this name; other [`EditError`]s when the text
/// is not a configuration mapping or the result is not valid.
pub fn remove_agent(content: &str, name: &str) -> Result<String, EditError> {
    let document = parse(content)?;
    let root = document.as_mapping().ok_or(EditError::NotAMapping)?;
    let unknown = || EditError::UnknownAgent {
        name: name.to_owned(),
    };
    let agents = root.get_sequence("agents").ok_or_else(unknown)?;
    let index = agents
        .values()
        .position(|agent| {
            agent
                .as_mapping()
                .and_then(|agent| agent.get("name"))
                .is_some_and(|written| is_name(&written, name))
        })
        .ok_or_else(unknown)?;
    agents.remove(index);
    if let Some(channels) = root.get_sequence("channels") {
        for channel in channels.values() {
            if let Some(members) = channel
                .as_mapping()
                .and_then(|channel| channel.get_sequence("agents"))
            {
                leave(&members, name);
            }
        }
    }
    validated(document.to_string())
}

/// Adds `entry` to the file at `path` and writes it, only when the result is valid.
///
/// ```
/// use sidekicks_config::{AgentEntry, Environment, append_agent_to_file};
///
/// let folder = std::env::temp_dir().join(format!("sidekicks-doc-append-{}", std::process::id()));
/// std::fs::create_dir_all(&folder).unwrap();
/// let path = folder.join("config.yaml");
/// std::fs::write(&path, "version: 1\nagents: []\n").unwrap();
/// let entry = AgentEntry { name: "bob".into(), command: "mm".into(), ..AgentEntry::default() };
/// let config = append_agent_to_file(&path, &entry, &Environment::default())?;
/// assert_eq!(config.agents[0].name, "bob");
/// # std::fs::remove_dir_all(folder).unwrap();
/// # Ok::<(), sidekicks_config::EditError>(())
/// ```
///
/// # Errors
///
/// See [`append_agent`]; also [`EditError::Config`] when the file cannot be read or written.
pub fn append_agent_to_file(
    path: impl AsRef<Path>,
    entry: &AgentEntry,
    environment: &Environment,
) -> Result<Config, EditError> {
    edit_file(path.as_ref(), environment, |content| {
        append_agent(content, entry)
    })
}

/// Removes the agent called `name` from the file at `path` and writes it, only when the
/// result is valid.
///
/// # Errors
///
/// See [`remove_agent`]; also [`EditError::Config`] when the file cannot be read or written.
pub fn remove_agent_from_file(
    path: impl AsRef<Path>,
    name: &str,
    environment: &Environment,
) -> Result<Config, EditError> {
    edit_file(path.as_ref(), environment, |content| {
        remove_agent(content, name)
    })
}

/// Reads the file, edits its text, and saves the result: [`save`] validates it against the real
/// path and environment before writing it atomically.
fn edit_file(
    path: &Path,
    environment: &Environment,
    edit: impl FnOnce(&str) -> Result<String, EditError>,
) -> Result<Config, EditError> {
    let content = fs::read_to_string(path).map_err(|source| ConfigError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let updated = edit(&content)?;
    Ok(save(path, &updated, environment)?)
}

fn parse(content: &str) -> Result<Document, EditError> {
    Document::from_str(content).map_err(|error| EditError::Syntax {
        detail: error.to_string(),
    })
}

/// Sets `agents` to an empty block list and returns it.
fn block_list(root: &Mapping) -> Result<Sequence, EditError> {
    root.set("agents", Sequence::new());
    root.get_sequence("agents").ok_or(EditError::AgentsNotAList)
}

/// Takes every `name` out of a channel's `agents`.
fn leave(members: &Sequence, name: &str) {
    let mut at = 0;
    while let Some(member) = members.get(at) {
        if is_name(&member, name) {
            members.remove(at);
        } else {
            at += 1;
        }
    }
}

fn is_name(node: &yaml_edit::YamlNode, name: &str) -> bool {
    node.as_scalar()
        .is_some_and(|scalar| scalar.as_string() == name)
}

/// `edited` when it is a valid configuration (ADR 0004: re-read and validate every edit).
fn validated(edited: String) -> Result<String, EditError> {
    Config::parse(
        edited.as_str(),
        Path::new(NEUTRAL_PATH),
        &Environment::default(),
    )?;
    Ok(edited)
}

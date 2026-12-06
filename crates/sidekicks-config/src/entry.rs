// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! An agent to add to a file, as the assistants describe it (Go: `AgentEntry`, `RuntimeEntry`,
//! `LifecycleEntry`), and its YAML nodes.

use std::collections::BTreeMap;

use yaml_edit::{Mapping, Sequence};

use crate::model::RuntimeKind;

/// An agent to add with [`append_agent`](crate::append_agent). Empty optional fields are left
/// out of the file; the values are written as given (paths are not resolved).
///
/// ```
/// use sidekicks_config::{AgentEntry, RuntimeEntry};
///
/// let entry = AgentEntry {
///     name: "claude".into(),
///     command: "sbx".into(),
///     args: vec!["env".into(), "exec".into(), "-i".into(), ".".into()],
///     runtime: Some(RuntimeEntry::sbx("claude")),
///     ..AgentEntry::default()
/// };
/// assert_eq!(entry.title, None);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AgentEntry {
    /// The name used with `@name`.
    pub name: String,
    /// The name shown.
    pub title: Option<String>,
    /// An emoji, a letter or `logo:<name>`.
    pub icon: Option<String>,
    /// One sentence shown in the `@` list.
    pub description: Option<String>,
    /// The program that speaks ACP.
    pub command: String,
    /// Its arguments, written as a flow list (`[a, b]`).
    pub args: Vec<String>,
    /// Variables added to its environment.
    pub env: BTreeMap<String, String>,
    /// The agent's folder.
    pub workspace: Option<String>,
    /// Where its files and terminal are; left out for `local`, the default.
    pub runtime: Option<RuntimeEntry>,
}

/// The `runtime` of an [`AgentEntry`].
///
/// ```
/// use sidekicks_config::{RuntimeEntry, RuntimeKind};
///
/// let runtime = RuntimeEntry::sbx("claude");
/// assert_eq!(runtime.kind, RuntimeKind::Sbx);
/// assert_eq!(runtime.sandbox.as_deref(), Some("claude"));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuntimeEntry {
    /// `type`.
    pub kind: RuntimeKind,
    /// `container`, for a `container` runtime.
    pub container: Option<String>,
    /// `sandbox`, for an `sbx` runtime.
    pub sandbox: Option<String>,
    /// `workspacePath`: the agent's folder inside its sandbox.
    pub workspace_path: Option<String>,
    /// Left out when it has no command and no folder.
    pub lifecycle: Option<LifecycleEntry>,
}

impl RuntimeEntry {
    /// An `sbx` runtime with its sandbox name.
    #[must_use]
    pub fn sbx(sandbox: impl Into<String>) -> Self {
        Self {
            kind: RuntimeKind::Sbx,
            sandbox: Some(sandbox.into()),
            ..Self::default()
        }
    }
}

/// The `runtime.lifecycle` of an [`AgentEntry`]: the commands that create, stop and remove a
/// sandbox, written as flow lists, and the folder they run in.
///
/// ```
/// use sidekicks_config::LifecycleEntry;
///
/// let lifecycle = LifecycleEntry {
///     create: vec!["sbx".into(), "env".into(), "create".into()],
///     ..LifecycleEntry::default()
/// };
/// assert!(lifecycle.stop.is_empty());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LifecycleEntry {
    /// `folder`.
    pub folder: Option<String>,
    /// `create`.
    pub create: Vec<String>,
    /// `stop`.
    pub stop: Vec<String>,
    /// `remove`.
    pub remove: Vec<String>,
}

impl AgentEntry {
    /// The entry as a YAML mapping, keys in the order of the Go version.
    pub(crate) fn to_mapping(&self) -> Mapping {
        let agent = Mapping::new();
        agent.set("name", self.name.as_str());
        set_optional(&agent, "title", self.title.as_deref());
        set_optional(&agent, "icon", self.icon.as_deref());
        set_optional(&agent, "description", self.description.as_deref());
        agent.set("command", self.command.as_str());
        set_list(&agent, "args", &self.args);
        if !self.env.is_empty() {
            let env = Mapping::new();
            for (key, value) in &self.env {
                env.set(key.as_str(), value.as_str());
            }
            agent.set("env", env);
        }
        set_optional(&agent, "workspace", self.workspace.as_deref());
        if let Some(runtime) = &self.runtime {
            agent.set("runtime", runtime.to_mapping());
        }
        agent
    }
}

impl RuntimeEntry {
    fn to_mapping(&self) -> Mapping {
        let runtime = Mapping::new();
        runtime.set("type", self.kind.as_str());
        set_optional(&runtime, "container", self.container.as_deref());
        set_optional(&runtime, "sandbox", self.sandbox.as_deref());
        set_optional(&runtime, "workspacePath", self.workspace_path.as_deref());
        if let Some(lifecycle) = &self.lifecycle {
            let written = Mapping::new();
            set_optional(&written, "folder", lifecycle.folder.as_deref());
            set_list(&written, "create", &lifecycle.create);
            set_list(&written, "stop", &lifecycle.stop);
            set_list(&written, "remove", &lifecycle.remove);
            if !written.is_empty() {
                runtime.set("lifecycle", written);
            }
        }
        runtime
    }
}

fn set_optional(mapping: &Mapping, key: &str, value: Option<&str>) {
    if let Some(value) = value {
        mapping.set(key, value);
    }
}

/// A non-empty list, written as a flow list (`[a, b]`) as the Go version does.
fn set_list(mapping: &Mapping, key: &str, items: &[String]) {
    if items.is_empty() {
        return;
    }
    let list = Sequence::new_flow();
    for item in items {
        list.push(item.as_str());
    }
    mapping.set(key, list);
}

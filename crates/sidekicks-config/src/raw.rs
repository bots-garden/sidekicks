// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The file as written: a strict serde model, every unknown key an error (Go: `rawConfig`).
//!
//! The JSON Schema is the validator of record; this model is the safety net behind it, so a key
//! added to the schema and forgotten here fails loudly instead of being dropped. A test checks
//! that both allow the same keys (`parity` below).

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use serde::de::{self, Deserializer, Visitor};

use crate::duration::parse_duration;
use crate::model::{
    Agent, AgentTools, Channel, CommandLine, Config, DEFAULT_AGENTS_FOLDER, Lifecycle, Limits,
    Runtime, RuntimeKind, Ui,
};
use crate::paths::Resolver;

/// The whole file.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RawConfig {
    version: u32,
    #[serde(default)]
    ui: Ui,
    #[serde(default)]
    limits: Limits,
    #[serde(default)]
    agent_tools: AgentTools,
    agents_folder: Option<String>,
    agents: Vec<RawAgent>,
    #[serde(default)]
    channels: Vec<Channel>,
}

/// One entry of `agents`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawAgent {
    name: String,
    title: Option<String>,
    icon: Option<String>,
    description: Option<String>,
    command: String,
    #[serde(default)]
    args: Vec<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    after_stop: Vec<String>,
    workspace: Option<String>,
    #[serde(default)]
    protect: Vec<String>,
    #[serde(default)]
    runtime: RawRuntime,
}

/// `runtime` of an agent.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RawRuntime {
    #[serde(rename = "type", default)]
    kind: RuntimeKind,
    container: Option<String>,
    sandbox: Option<String>,
    workspace_path: Option<String>,
    #[serde(default)]
    lifecycle: RawLifecycle,
}

/// `runtime.lifecycle` of an agent.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLifecycle {
    folder: Option<String>,
    #[serde(default)]
    create: Vec<String>,
    #[serde(default)]
    stop: Vec<String>,
    #[serde(default)]
    remove: Vec<String>,
}

impl RawConfig {
    /// The configuration of the file at `path` (absolute), its paths resolved with `home`.
    pub(crate) fn into_config(self, path: &Path, home: Option<&Path>, source: String) -> Config {
        let base = path.parent().unwrap_or(path);
        let resolver = Resolver::new(base, home);
        Config {
            path: path.to_path_buf(),
            version: self.version,
            ui: self.ui,
            limits: self.limits,
            agent_tools: self.agent_tools,
            agents_folder: resolver.path(
                self.agents_folder
                    .as_deref()
                    .unwrap_or(DEFAULT_AGENTS_FOLDER),
            ),
            agents: self
                .agents
                .into_iter()
                .map(|agent| agent.into_agent(resolver))
                .collect(),
            channels: self.channels,
            warnings: Vec::new(),
            source,
        }
    }
}

impl RawAgent {
    fn into_agent(self, resolver: Resolver<'_>) -> Agent {
        let workspace = resolver.path(self.workspace.as_deref().unwrap_or("."));
        let lifecycle = self.runtime.lifecycle;
        Agent {
            title: self.title.unwrap_or_else(|| self.name.clone()),
            name: self.name,
            icon: self.icon,
            description: self.description,
            command: resolver.program(&self.command),
            args: self.args,
            env: self.env,
            after_stop: command_line(self.after_stop, resolver),
            protect: self.protect,
            runtime: Runtime {
                kind: self.runtime.kind,
                container: self.runtime.container,
                sandbox: self.runtime.sandbox,
                workspace_path: self.runtime.workspace_path,
                lifecycle: Lifecycle {
                    folder: lifecycle
                        .folder
                        .map_or_else(|| workspace.clone(), |folder| resolver.path(&folder)),
                    create: command_line(lifecycle.create, resolver),
                    stop: command_line(lifecycle.stop, resolver),
                    remove: command_line(lifecycle.remove, resolver),
                },
            },
            workspace,
        }
    }
}

/// A written command (`[program, args…]`), its program resolved like `command`; `None` when empty.
fn command_line(written: Vec<String>, resolver: Resolver<'_>) -> Option<CommandLine> {
    let mut parts = written.into_iter();
    let program = parts.next()?;
    Some(CommandLine {
        program: resolver.program(&program),
        args: parts.collect(),
    })
}

/// Reads `limits.stopIdleAgentsAfter`: a Go duration as text, or the number `0`.
pub(crate) fn idle_duration<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Duration, D::Error> {
    deserializer.deserialize_any(IdleDuration)
}

struct IdleDuration;

impl Visitor<'_> for IdleDuration {
    type Value = Duration;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a duration such as 30s, 10m or 1h30m, or 0")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Duration, E> {
        parse_duration(text).map_err(E::custom)
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<Duration, E> {
        if number == 0 {
            Ok(Duration::ZERO)
        } else {
            Err(E::custom(format!(
                "\"{number}\" is not a valid duration (e.g. 30s, 10m, 1h30m, or 0)"
            )))
        }
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<Duration, E> {
        match u64::try_from(number) {
            Ok(number) => self.visit_u64(number),
            Err(_) => Err(E::invalid_value(de::Unexpected::Signed(number), &self)),
        }
    }
}

#[cfg(test)]
mod parity;

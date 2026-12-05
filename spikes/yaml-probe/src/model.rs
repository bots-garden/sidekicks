//! A strict serde model of the configuration: every unknown key is an error.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Config {
    pub version: u32,
    #[serde(default)]
    pub ui: Ui,
    #[serde(default)]
    pub limits: Limits,
    #[serde(default)]
    pub agent_tools: AgentTools,
    pub agents_folder: Option<String>,
    pub agents: Vec<Agent>,
    #[serde(default)]
    pub channels: Vec<Channel>,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ui {
    pub theme: Option<String>,
    pub language: Option<String>,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Limits {
    pub max_running_agents: Option<u32>,
    /// `10m`, `1h30m`, `0`: text or the number 0, parsed apart.
    pub stop_idle_agents_after: Option<Value>,
    pub max_agent_handoffs: Option<u32>,
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct AgentTools {
    pub enabled: Option<bool>,
    #[serde(default)]
    pub offer: Vec<String>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Agent {
    pub name: String,
    pub title: Option<String>,
    pub icon: Option<String>,
    pub description: Option<String>,
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub after_stop: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    pub workspace: Option<String>,
    #[serde(default)]
    pub protect: Vec<String>,
    #[serde(default)]
    pub runtime: Runtime,
}

impl Agent {
    /// Only agents that run in an sbx sandbox are supported (decision of 2026-12-04).
    pub fn is_supported(&self) -> bool {
        self.runtime.kind == RuntimeKind::Sbx
    }
}

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Runtime {
    #[serde(rename = "type", default)]
    pub kind: RuntimeKind,
    pub container: Option<String>,
    pub sandbox: Option<String>,
    pub workspace_path: Option<String>,
    pub lifecycle: Option<Lifecycle>,
}

#[derive(Debug, Default, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RuntimeKind {
    /// The Go default when `runtime` is absent.
    #[default]
    Local,
    Container,
    Sbx,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Lifecycle {
    pub folder: Option<String>,
    #[serde(default)]
    pub create: Vec<String>,
    #[serde(default)]
    pub stop: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
}

#[derive(Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Channel {
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub agents: Vec<String>,
}

pub fn parse(content: &str) -> Result<Config, serde_yaml_ng::Error> {
    serde_yaml_ng::from_str(content)
}

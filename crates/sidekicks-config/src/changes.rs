// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What a reload changes for the agents already there (Go: the `outdated` flag of
//! `agents.Manager.Reconfigure`).

use crate::model::{AgentTools, Config};
use crate::rules::AGENT_TOOL_NAMES;

impl Config {
    /// The agents of `self` still in `newer` whose definition changed, or to which `newer`
    /// offers other tools (`agentTools`), in the order of `newer`.
    ///
    /// A running agent among them keeps its old definition and its old tools until it is
    /// restarted: the interface says "restart to apply". Agents added or removed are not in
    /// the list.
    ///
    /// ```
    /// # use std::path::Path;
    /// use sidekicks_config::{Config, Environment};
    ///
    /// let parse = |text: &str| {
    ///     Config::parse(text, Path::new("/team/config.yaml"), &Environment::default()).unwrap()
    /// };
    /// let before = parse("version: 1\nagents:\n  - {name: a, command: mm}\n  - {name: b, command: mm}\n");
    /// let args = parse("version: 1\nagents:\n  - {name: a, command: mm, args: [-v]}\n  - {name: b, command: mm}\n");
    /// assert_eq!(before.changed_agents(&args), ["a"]);
    ///
    /// let no_tools = parse("version: 1\nagentTools: {enabled: false}\nagents:\n  - {name: a, command: mm}\n  - {name: b, command: mm}\n");
    /// assert_eq!(before.changed_agents(&no_tools), ["a", "b"]);
    /// assert!(before.changed_agents(&before).is_empty());
    /// ```
    #[must_use]
    pub fn changed_agents(&self, newer: &Config) -> Vec<String> {
        let tools_changed = offered(&self.agent_tools) != offered(&newer.agent_tools);
        newer
            .agents
            .iter()
            .filter(|agent| {
                self.agent(&agent.name)
                    .is_some_and(|before| tools_changed || before != *agent)
            })
            .map(|agent| agent.name.clone())
            .collect()
    }
}

/// The tools offered to every agent.
fn offered(tools: &AgentTools) -> Vec<&'static str> {
    AGENT_TOOL_NAMES
        .into_iter()
        .filter(|name| tools.offers(name))
        .collect()
}

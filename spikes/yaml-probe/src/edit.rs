//! Appending and removing an agent with `yaml-edit`, keeping comments and style.

use std::str::FromStr;

use yaml_edit::{Document, Mapping, Sequence};

pub struct AgentEntry {
    pub name: String,
    pub title: Option<String>,
    pub icon: Option<String>,
    pub command: String,
    pub args: Vec<String>,
    pub sandbox: Option<String>,
}

pub fn append_agent(content: &str, entry: &AgentEntry) -> Result<String, String> {
    let doc = Document::from_str(content).map_err(|e| e.to_string())?;
    let root = doc
        .as_mapping()
        .ok_or("the configuration is not a YAML mapping")?;

    // `agents: []` is a flow sequence; a block list reads better once it has entries.
    let agents = match root.get_sequence("agents") {
        Some(agents) if agents.is_empty() && agents.is_flow_style() => {
            root.set("agents", Sequence::new());
            root.get_sequence("agents").ok_or("agents is not a list")?
        }
        Some(agents) => agents,
        None => {
            root.set("agents", Sequence::new());
            root.get_sequence("agents").ok_or("agents is not a list")?
        }
    };

    let agent = Mapping::new();
    agent.set("name", entry.name.as_str());
    if let Some(title) = &entry.title {
        agent.set("title", title.as_str());
    }
    if let Some(icon) = &entry.icon {
        agent.set("icon", icon.as_str());
    }
    agent.set("command", entry.command.as_str());
    if !entry.args.is_empty() {
        let args = Sequence::new_flow();
        for arg in &entry.args {
            args.push(arg.as_str());
        }
        agent.set("args", args);
    }
    if let Some(sandbox) = &entry.sandbox {
        let runtime = Mapping::new();
        runtime.set("type", "sbx");
        runtime.set("sandbox", sandbox.as_str());
        agent.set("runtime", runtime);
    }
    agents.push(agent);
    Ok(doc.to_string())
}

/// Removes the agent called `name`, and its name in the channels that list it.
pub fn remove_agent(content: &str, name: &str) -> Result<String, String> {
    let doc = Document::from_str(content).map_err(|e| e.to_string())?;
    let root = doc
        .as_mapping()
        .ok_or("the configuration is not a YAML mapping")?;
    let agents = root
        .get_sequence("agents")
        .ok_or_else(|| format!("no agent is called {name:?} in the configuration"))?;
    let index = agents
        .values()
        .position(|agent| {
            agent
                .as_mapping()
                .and_then(|m| m.get("name"))
                .and_then(|n| n.as_scalar().map(|s| s.as_string()))
                .is_some_and(|n| n == name)
        })
        .ok_or_else(|| format!("no agent is called {name:?} in the configuration"))?;
    agents.remove(index);

    if let Some(channels) = root.get_sequence("channels") {
        for channel in channels.values() {
            let Some(members) = channel.as_mapping().and_then(|m| m.get_sequence("agents")) else {
                continue;
            };
            let mut at = 0;
            while at < members.len() {
                let is_it = members
                    .get(at)
                    .and_then(|n| n.as_scalar().map(|s| s.as_string()))
                    .is_some_and(|n| n == name);
                if is_it {
                    members.remove(at);
                } else {
                    at += 1;
                }
            }
        }
    }
    Ok(doc.to_string())
}

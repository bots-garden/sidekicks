// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The rules JSON Schema cannot express (Go: `crossEntryProblems`, `commandWarnings`,
//! `toolWarnings`, `logoWarnings`), and the warning about unsupported runtimes.

use std::collections::HashSet;

use crate::environment::Environment;
use crate::locate::{Locator, display_path, path};
use crate::model::{Agent, Config};
use crate::problem::{Problem, ProblemKind};

/// The tools Sidekicks can offer the agents, the names `agentTools.offer` accepts (Go:
/// `AgentToolNames`). The tools themselves come with the mini-me epic (#118).
pub const AGENT_TOOL_NAMES: [&str; 6] = [
    "memory_pressure",
    "about_sidekicks",
    "current_channel",
    "list_channels",
    "list_agents",
    "search_messages",
];

/// The logos Sidekicks ships, the names an `icon: logo:<name>` accepts (Go: `LogoNames`).
pub const LOGO_NAMES: [&str; 6] = [
    "claude",
    "gemini",
    "antigravity",
    "openai",
    "mistral",
    "copilot",
];

/// What starts an icon that is a logo: `icon: "logo:claude"`.
pub const LOGO_PREFIX: &str = "logo:";

/// A problem at `segments`, located on the value there.
fn located(locator: &Locator<'_>, segments: &[&str], kind: ProblemKind) -> Problem {
    let path = path(segments);
    let (line, column) = locator.value(&path);
    Problem {
        line,
        column,
        path: display_path(&path),
        kind,
    }
}

/// Unique agent names, unique channel names, channel members that are agents.
pub(crate) fn cross_entry_problems(config: &Config, locator: &Locator<'_>) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut agents = HashSet::new();
    for (index, agent) in config.agents.iter().enumerate() {
        if !agents.insert(agent.name.as_str()) {
            let kind = ProblemKind::DuplicateAgent {
                name: agent.name.clone(),
            };
            problems.push(located(
                locator,
                &["agents", &index.to_string(), "name"],
                kind,
            ));
        }
    }
    let mut channels = HashSet::new();
    for (index, channel) in config.channels.iter().enumerate() {
        let index = index.to_string();
        if !channels.insert(channel.name.as_str()) {
            let kind = ProblemKind::DuplicateChannel {
                name: channel.name.clone(),
            };
            problems.push(located(locator, &["channels", &index, "name"], kind));
        }
        for (member, name) in channel.agents.iter().enumerate() {
            if !agents.contains(name.as_str()) {
                let kind = ProblemKind::UnknownMember {
                    agent: name.clone(),
                };
                let at = ["channels", &index, "agents", &member.to_string()];
                problems.push(located(locator, &at, kind));
            }
        }
    }
    problems
}

/// What does not prevent using the configuration: unsupported runtimes, programs not found,
/// unknown tools and logos; in the order of the file.
pub(crate) fn warnings(
    config: &Config,
    locator: &Locator<'_>,
    environment: &Environment,
) -> Vec<Problem> {
    let mut warnings = Vec::new();
    for (index, agent) in config.agents.iter().enumerate() {
        let index = index.to_string();
        warnings.extend(runtime_warning(agent, &index, locator));
        warnings.extend(command_warnings(agent, &index, locator, environment));
        warnings.extend(logo_warning(agent, &index, locator));
    }
    warnings.extend(tool_warnings(config, locator));
    warnings.sort_by_key(|warning| (warning.line, warning.column));
    warnings
}

/// The agent runs with a runtime Sidekicks does not support: it loads, and is never started.
fn runtime_warning(agent: &Agent, index: &str, locator: &Locator<'_>) -> Option<Problem> {
    if agent.is_supported() {
        return None;
    }
    let runtime = ["agents", index, "runtime", "type"];
    Some(match locator.scalar(&path(&runtime)) {
        Some(written) => located(
            locator,
            &runtime,
            ProblemKind::UnsupportedRuntime {
                agent: agent.name.clone(),
                runtime: written,
            },
        ),
        None => located(
            locator,
            &["agents", index, "name"],
            ProblemKind::UnsupportedDefaultRuntime {
                agent: agent.name.clone(),
            },
        ),
    })
}

/// The `command` and `afterStop` programs that cannot be found. They stay warnings: the program
/// may be installed later. An unsupported agent is never started, so its programs are not looked
/// for (the Go version, which ran local agents, looked for every agent's).
fn command_warnings(
    agent: &Agent,
    index: &str,
    locator: &Locator<'_>,
    environment: &Environment,
) -> Vec<Problem> {
    if !agent.is_supported() {
        return Vec::new();
    }
    let after_stop = agent.after_stop.as_ref().map(|line| &line.program);
    [("command", Some(&agent.command)), ("afterStop", after_stop)]
        .into_iter()
        .filter_map(|(key, program)| {
            let program = program.filter(|program| !environment.finds(program))?;
            let kind = ProblemKind::CommandNotFound {
                command: program.display().to_string(),
                agent: agent.name.clone(),
            };
            Some(located(locator, &["agents", index, key], kind))
        })
        .collect()
}

/// An icon `logo:<name>` whose logo Sidekicks does not ship: the agent shows a letter.
fn logo_warning(agent: &Agent, index: &str, locator: &Locator<'_>) -> Option<Problem> {
    let name = agent.icon.as_deref()?.trim().strip_prefix(LOGO_PREFIX)?;
    if LOGO_NAMES.contains(&name) {
        return None;
    }
    let kind = ProblemKind::UnknownLogo {
        name: name.to_owned(),
        logos: LOGO_NAMES.map(str::to_owned).to_vec(),
    };
    Some(located(locator, &["agents", index, "icon"], kind))
}

/// The names of `agentTools.offer` that are no tool: they offer nothing, the others still work.
fn tool_warnings(config: &Config, locator: &Locator<'_>) -> Vec<Problem> {
    let offer = config.agent_tools.offer.as_deref().unwrap_or_default();
    offer
        .iter()
        .enumerate()
        .filter(|(_, name)| !AGENT_TOOL_NAMES.contains(&name.as_str()))
        .map(|(index, name)| {
            let kind = ProblemKind::UnknownTool {
                name: name.clone(),
                tools: AGENT_TOOL_NAMES.map(str::to_owned).to_vec(),
            };
            located(locator, &["agentTools", "offer", &index.to_string()], kind)
        })
        .collect()
}

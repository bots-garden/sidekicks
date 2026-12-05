// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Issue #32: the model, its defaults, strict parsing, durations, unsupported runtimes, and the
//! round trip that leaves a Go-era file as it was written.

mod common;

use std::path::Path;
use std::time::Duration;

use common::{TempDir, environment, fixture, fixture_path, fixtures, parse};
use sidekicks_config::{Config, ConfigError, Environment, Language, RuntimeKind, Theme, save};

const MINIMAL: &str = "version: 1\nagents:\n  - name: alice\n    command: sh\n";

#[test]
fn a_minimal_file_gets_the_documented_defaults() {
    let config = parse(MINIMAL).unwrap();
    assert_eq!(config.version, 1);
    assert_eq!(config.ui.theme, Theme::System);
    assert_eq!(config.ui.language, Language::En);
    assert_eq!(config.limits.max_running_agents, 2);
    assert_eq!(
        config.limits.stop_idle_agents_after,
        Duration::from_mins(10)
    );
    assert_eq!(config.limits.max_agent_handoffs, 3);
    assert!(config.agent_tools.enabled);
    assert_eq!(config.agent_tools.offer, None);
    assert_eq!(
        config.agents_folder,
        Path::new("/home/me/Documents/Sidekicks-Agents")
    );
    assert_eq!(config.channels.len(), 0);

    let alice = &config.agents[0];
    assert_eq!(alice.title, "alice");
    assert_eq!(alice.runtime.kind, RuntimeKind::Local);
    assert_eq!(alice.workspace, Path::new("/home/me/team"));
    assert_eq!(alice.runtime.lifecycle.folder, alice.workspace);
    assert!(alice.runtime.lifecycle.is_empty());
    assert_eq!(alice.after_stop, None);
}

#[test]
fn every_go_era_valid_file_loads() {
    for name in fixtures("valid") {
        let path = fixture_path(&name);
        let config =
            Config::load(&path, &environment()).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(config.path, path, "{name}");
        assert_eq!(config.source(), fixture(&name), "{name}");
    }
}

#[test]
fn ui_and_limits_are_read() {
    let config = parse(
        "version: 1\nui:\n  theme: dark\n  language: fr\nlimits:\n  maxRunningAgents: 3\n  stopIdleAgentsAfter: 0\n  maxAgentHandoffs: 0\nagents: []\n",
    )
    .unwrap();
    assert_eq!(config.ui.theme, Theme::Dark);
    assert_eq!(config.ui.language, Language::Fr);
    assert_eq!(config.limits.max_running_agents, 3);
    assert_eq!(config.limits.stop_idle_agents_after, Duration::ZERO);
    assert_eq!(config.limits.max_agent_handoffs, 0);
}

#[test]
fn every_duration_form_is_read() {
    let cases = [
        ("30s", Duration::from_secs(30)),
        ("10m", Duration::from_mins(10)),
        ("1h30m", Duration::from_mins(90)),
        ("1.5h", Duration::from_mins(90)),
        ("250ms", Duration::from_millis(250)),
        ("0", Duration::ZERO),
        ("\"0\"", Duration::ZERO),
    ];
    for (written, expected) in cases {
        let config = parse(&format!(
            "version: 1\nlimits:\n  stopIdleAgentsAfter: {written}\nagents: []\n"
        ))
        .unwrap_or_else(|error| panic!("{written}: {error}"));
        assert_eq!(config.limits.stop_idle_agents_after, expected, "{written}");
    }
}

#[test]
fn a_bad_duration_is_refused_on_its_line() {
    for written in ["ten minutes", "5", "-1", "10"] {
        let error = parse(&format!(
            "version: 1\nlimits:\n  stopIdleAgentsAfter: {written}\nagents: []\n"
        ))
        .unwrap_err();
        assert_eq!(error.problems().len(), 1, "{written}");
        assert_eq!(error.problems()[0].line, 3, "{written}: {error}");
    }
}

#[test]
fn an_unknown_key_is_refused_with_its_place_and_the_known_keys() {
    // The schema reports it first (the model is the safety net behind it, see src/raw/parity.rs).
    let error = parse("version: 1\nagents:\n  - name: alice\n    command: mm\n    comand: mm\n")
        .unwrap_err();
    let [problem] = error.problems() else {
        panic!("one problem: {error}");
    };
    assert_eq!((problem.line, problem.column), (5, 5));
    assert_eq!(
        problem.message(Language::En),
        "unknown key \"comand\"; did you mean \"command\"?"
    );
}

#[test]
fn values_outside_the_enums_are_refused() {
    for text in [
        "version: 1\nui:\n  theme: blue\nagents: []\n",
        "version: 1\nui:\n  language: de\nagents: []\n",
        "version: 1\nagents:\n  - name: a\n    command: mm\n    runtime:\n      type: vm\n",
        "version: 1\nagentTools:\n  enabled: yes please\nagents: []\n",
    ] {
        assert!(parse(text).is_err(), "{text}");
    }
}

#[test]
fn paths_are_resolved_against_the_folder_of_the_file() {
    let config = parse(
        "version: 1
agentsFolder: ../agents
agents:
  - name: relative
    command: ../scripts/agents.sh
    workspace: ../agents/alice
  - name: absolute
    command: /usr/bin/env
    workspace: /srv/agent
  - name: home
    command: mm
    workspace: ~/agents/bob
",
    )
    .unwrap();
    assert_eq!(config.agents_folder, Path::new("/home/me/agents"));
    let [relative, absolute, home] = &config.agents[..] else {
        panic!("three agents");
    };
    assert_eq!(relative.command, Path::new("/home/me/scripts/agents.sh"));
    assert_eq!(relative.workspace, Path::new("/home/me/agents/alice"));
    assert_eq!(absolute.command, Path::new("/usr/bin/env"));
    assert_eq!(absolute.workspace, Path::new("/srv/agent"));
    assert_eq!(home.command, Path::new("mm"));
    assert_eq!(home.workspace, Path::new("/home/me/agents/bob"));
}

#[test]
fn after_stop_and_lifecycle_are_resolved_like_the_command() {
    let config = parse(
        "version: 1
agents:
  - name: milo
    command: sbx
    workspace: agents/milo
    afterStop: [./scripts/unload.sh, milo]
    runtime:
      type: sbx
      sandbox: milo-sbx
      lifecycle:
        create: [sbx, env, create, --force]
        stop: [sbx, stop, milo-sbx]
  - name: kit
    command: sbx
    runtime:
      type: sbx
      sandbox: kit-sbx
      lifecycle:
        folder: ~/kits
        remove: [./scripts/remove.sh, kit-sbx]
",
    )
    .unwrap();
    let milo = &config.agents[0];
    let after_stop = milo.after_stop.as_ref().unwrap();
    assert_eq!(
        after_stop.program,
        Path::new("/home/me/team/scripts/unload.sh")
    );
    assert_eq!(after_stop.args, ["milo"]);
    let lifecycle = &milo.runtime.lifecycle;
    assert_eq!(lifecycle.folder, Path::new("/home/me/team/agents/milo"));
    let create = lifecycle.create.as_ref().unwrap();
    assert_eq!(create.program, Path::new("sbx"));
    assert_eq!(create.args, ["env", "create", "--force"]);
    assert!(lifecycle.remove.is_none());

    let kit = &config.agents[1].runtime.lifecycle;
    assert_eq!(kit.folder, Path::new("/home/me/kits"));
    assert_eq!(
        kit.remove.as_ref().unwrap().program,
        Path::new("/home/me/team/scripts/remove.sh")
    );
}

#[test]
fn unsupported_runtimes_load_flagged_with_all_their_keys() {
    let config = Config::load(fixture_path("valid/runtimes.yaml"), &environment()).unwrap();
    let kinds: Vec<(&str, RuntimeKind, bool)> = config
        .agents
        .iter()
        .map(|agent| {
            (
                agent.name.as_str(),
                agent.runtime.kind,
                agent.is_supported(),
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("local-agent", RuntimeKind::Local, false),
            ("in_container", RuntimeKind::Container, false),
            ("sandboxed", RuntimeKind::Sbx, true),
            ("recreated", RuntimeKind::Sbx, true),
            ("composed", RuntimeKind::Container, false),
        ]
    );

    let local = config.agent("local-agent").unwrap();
    assert_eq!(local.env["LLMMAN_URL"], "http://127.0.0.1:17434");
    let composed = &config.agent("composed").unwrap().runtime;
    assert_eq!(composed.container.as_deref(), Some("team-scout-1"));
    assert_eq!(composed.lifecycle.folder, fixture_path("valid/team"));
    assert_eq!(
        composed.lifecycle.remove.as_ref().unwrap().args,
        [
            "compose",
            "-f",
            "compose.yaml",
            "rm",
            "--stop",
            "--force",
            "scout"
        ]
    );
    let in_container = &config.agent("in_container").unwrap().runtime;
    assert_eq!(in_container.workspace_path.as_deref(), Some("/workspace"));
}

#[test]
fn an_agent_without_runtime_is_local_hence_unsupported() {
    let agent = &parse(MINIMAL).unwrap().agents[0];
    assert_eq!(agent.runtime.kind, RuntimeKind::Local);
    assert!(!agent.is_supported());
}

#[test]
fn the_mini_me_keys_of_a_go_era_file_load() {
    let config = parse(
        "version: 1
agentTools:
  enabled: true
  offer: [memory_pressure, list_agents]
agentsFolder: ~/Sidekicks-Agents
agents: []
",
    )
    .unwrap();
    assert!(config.agent_tools.offers("list_agents"));
    assert!(!config.agent_tools.offers("search_messages"));
    assert_eq!(config.agents_folder, Path::new("/home/me/Sidekicks-Agents"));

    let disabled = parse("version: 1\nagentTools:\n  enabled: false\nagents: []\n").unwrap();
    assert!(!disabled.agent_tools.offers("list_agents"));
    let none = parse("version: 1\nagentTools:\n  offer: []\nagents: []\n").unwrap();
    assert!(!none.agent_tools.offers("list_agents"));
}

#[test]
fn a_missing_file_is_a_read_error() {
    let folder = TempDir::new();
    let error = Config::load(folder.path().join("none.yaml"), &environment()).unwrap_err();
    assert!(matches!(error, ConfigError::Read { .. }), "{error}");
}

#[test]
fn saving_a_go_era_file_leaves_it_byte_for_byte() {
    let folder = TempDir::new();
    let original = fixture("valid/runtimes.yaml");
    let loaded = Config::load(fixture_path("valid/runtimes.yaml"), &environment()).unwrap();

    let path = folder.path().join("config.yaml");
    save(&path, loaded.source(), &environment()).unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);

    let reloaded = Config::load(&path, &environment()).unwrap();
    let names = |config: &Config| -> Vec<String> {
        config
            .agents
            .iter()
            .map(|agent| agent.name.clone())
            .collect()
    };
    assert_eq!(names(&reloaded), names(&loaded));
    assert!(!reloaded.agent("local-agent").unwrap().is_supported());
}

#[test]
fn an_invalid_file_is_never_saved() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    save(&path, MINIMAL, &environment()).unwrap();
    let error = save(&path, "version: 1\nagents:\n  - nme: x\n", &environment()).unwrap_err();
    assert!(matches!(error, ConfigError::Invalid { .. }), "{error}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), MINIMAL);
    // Nothing but the file is left in the folder: the temporary file is renamed or removed.
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 1);
}

#[test]
fn without_a_home_the_tilde_is_a_relative_name() {
    let config = Config::parse(
        "version: 1\nagents: []\n",
        Path::new(common::PATH),
        &Environment::default(),
    )
    .unwrap();
    assert_eq!(
        config.agents_folder,
        Path::new("/home/me/team/~/Documents/Sidekicks-Agents")
    );
}

/// The last YAML block of a page of `docs/`.
fn last_yaml_block(page: &str) -> String {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs")
            .join(page),
    )
    .unwrap();
    let start = text.rfind("```yaml\n").expect("a YAML block") + "```yaml\n".len();
    let length = text[start..].find("```").expect("the end of the block");
    text[start..start + length].to_owned()
}

#[test]
fn the_documented_full_examples_load() {
    for page in [
        "en/reference/configuration.md",
        "fr/reference/configuration.md",
    ] {
        let config =
            parse(&last_yaml_block(page)).unwrap_or_else(|error| panic!("{page}: {error}"));
        let supported: Vec<bool> = config
            .agents
            .iter()
            .map(sidekicks_config::Agent::is_supported)
            .collect();
        assert_eq!(supported, [true, false], "{page}");
    }
}

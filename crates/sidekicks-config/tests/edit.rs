// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Adding and removing an agent keeps the rest of the file byte for byte (#35, ADR 0004).

mod common;

use std::collections::BTreeMap;

use common::{TempDir, environment, fixture, parse};
use sidekicks_config::{
    AgentEntry, EditError, LifecycleEntry, ProblemKind, RuntimeEntry, append_agent,
    append_agent_to_file, remove_agent, remove_agent_from_file,
};

fn entry() -> AgentEntry {
    AgentEntry {
        name: "antigravity".into(),
        title: Some("Antigravity 🚀".into()),
        icon: Some("🚀".into()),
        command: "sbx".into(),
        args: ["env", "exec", "-i", ".", "--", "agy", "acp"]
            .map(String::from)
            .to_vec(),
        runtime: Some(RuntimeEntry::sbx("antigravity")),
        ..AgentEntry::default()
    }
}

/// The lines of `edited` that are not in `original`, checking that every line of `original`
/// is still there, in order: nothing else was touched.
fn only_added(original: &str, edited: &str) -> Vec<String> {
    let mut added = Vec::new();
    let mut original = original.lines().peekable();
    for line in edited.lines() {
        if original.peek() == Some(&line) {
            original.next();
        } else {
            added.push(line.to_owned());
        }
    }
    assert!(
        original.peek().is_none(),
        "a line of the original was changed or lost: {:?}",
        original.peek()
    );
    added
}

fn names(text: &str) -> Vec<String> {
    parse(text)
        .unwrap()
        .agents
        .into_iter()
        .map(|agent| agent.name)
        .collect()
}

#[test]
fn appending_changes_nothing_but_the_new_entry() {
    let original = fixture("edit/rich.yaml");
    let edited = append_agent(&original, &entry()).unwrap();
    let added = only_added(&original, &edited);
    assert_eq!(added.len(), 8, "{added:#?}");
    assert!(edited.contains("title: Antigravity 🚀"), "{edited}");
    assert!(!edited.contains("\\U"), "emoji must not be escaped");
    assert!(edited.contains("# Sidekicks configuration — edited by hand, keep my comments!"));
    assert!(edited.contains("title: \"Claude 🤖\""));
    assert!(edited.contains("description: 'Writes: \"texts\" and code'"));
    assert!(edited.contains("sandbox: claude   # created by sbx env create"));
    assert!(edited.contains("agents: [claude, codex]   # everybody"));
    assert_eq!(names(&edited), ["claude", "codex", "antigravity"]);
}

#[test]
fn every_field_of_an_entry_is_written_and_read_back() {
    let full = AgentEntry {
        description: Some("Translates".into()),
        env: BTreeMap::from([("LANG".into(), "fr".into())]),
        workspace: Some("agents/antigravity".into()),
        runtime: Some(RuntimeEntry {
            workspace_path: Some("/home/agent/work".into()),
            lifecycle: Some(LifecycleEntry {
                folder: Some("agents/antigravity".into()),
                create: vec!["sbx".into(), "env".into(), "create".into()],
                stop: Vec::new(),
                remove: vec!["sbx".into(), "env".into(), "rm".into()],
            }),
            ..RuntimeEntry::sbx("antigravity")
        }),
        ..entry()
    };
    let edited = append_agent("version: 1\nagents: []\n", &full).unwrap();
    let config = parse(&edited).unwrap();
    let agent = config.agent("antigravity").unwrap();
    assert_eq!(agent.description.as_deref(), Some("Translates"));
    assert_eq!(agent.env["LANG"], "fr");
    assert_eq!(
        agent.runtime.workspace_path.as_deref(),
        Some("/home/agent/work")
    );
    assert!(agent.runtime.lifecycle.create.is_some());
    assert!(agent.runtime.lifecycle.stop.is_none());
    assert!(edited.contains("create: [sbx, env, create]"), "{edited}");
}

#[test]
fn an_empty_flow_list_becomes_a_block_list() {
    let edited = append_agent(&fixture("edit/empty-agents.yaml"), &entry()).unwrap();
    assert!(
        edited.contains("agents:\n  - name: antigravity"),
        "{edited}"
    );
    assert!(edited.contains("# no agent yet"));
}

#[test]
fn a_missing_agents_key_is_created() {
    let edited = append_agent(&fixture("edit/no-agents.yaml"), &entry()).unwrap();
    assert!(
        edited.contains("agents:\n  - name: antigravity"),
        "{edited}"
    );
    assert!(edited.contains("theme: light"));
}

#[test]
fn agents_that_is_not_a_list_is_refused() {
    let error = append_agent("version: 1\nagents: 3\n", &entry()).unwrap_err();
    assert!(matches!(error, EditError::AgentsNotAList), "{error}");
    let error = append_agent("- a list\n", &entry()).unwrap_err();
    assert!(matches!(error, EditError::NotAMapping), "{error}");
}

#[test]
fn unsupported_agents_of_a_go_era_file_are_left_byte_for_byte() {
    // local, container and sbx agents, with lifecycles.
    let original = fixture("valid/runtimes.yaml");
    let edited = append_agent(&original, &entry()).unwrap();
    assert_eq!(only_added(&original, &edited).len(), 8, "{edited}");
    let removed = remove_agent(&original, "sandboxed").unwrap();
    let kept = only_added(&removed, &original);
    assert!(
        kept.iter().all(|line| !line.contains("local")
            && !line.contains("container")
            && !line.contains("composed")),
        "only the sandboxed entry may go: {kept:#?}"
    );
}

#[test]
fn a_duplicate_name_is_refused_and_nothing_is_returned() {
    let original = fixture("edit/rich.yaml");
    let claude = AgentEntry {
        name: "claude".into(),
        ..entry()
    };
    let error = append_agent(&original, &claude).unwrap_err();
    let EditError::Config(error) = error else {
        panic!("{error}")
    };
    assert!(matches!(
        &error.problems()[0].kind,
        ProblemKind::DuplicateAgent { name } if name == "claude"
    ));
}

#[test]
fn an_invalid_entry_is_refused() {
    let bad = AgentEntry {
        name: "Not A Name".into(),
        ..entry()
    };
    assert!(matches!(
        append_agent(&fixture("edit/rich.yaml"), &bad),
        Err(EditError::Config(_))
    ));
}

#[test]
fn removing_an_agent_takes_its_name_out_of_the_channels() {
    let original = fixture("edit/rich.yaml");
    let edited = remove_agent(&original, "claude").unwrap();
    assert!(!edited.contains("name: claude"));
    assert!(edited.contains("agents: [codex]   # everybody"), "{edited}");
    assert_eq!(names(&edited), ["codex"]);
    assert!(matches!(
        remove_agent(&original, "nobody"),
        Err(EditError::UnknownAgent { name }) if name == "nobody"
    ));
}

#[test]
fn removing_the_last_agent_leaves_a_valid_file() {
    let edited = remove_agent(&fixture("edit/single.yaml"), "solo").unwrap();
    assert!(names(&edited).is_empty(), "{edited}");
}

/// Known difference with the Go version (yaml.v3 attaches a head comment to its node).
#[test]
fn the_comment_above_a_removed_entry_stays() {
    let edited = remove_agent(&fixture("edit/rich.yaml"), "claude").unwrap();
    assert!(edited.contains("# The Claude agent"));
}

#[test]
fn tricky_values_survive_a_round_trip() {
    let tricky = [
        "Q&A: yes/no #1",
        "true",
        "no",
        "null",
        "~",
        "0123",
        "1e3",
        "- starts with a dash",
        "# starts with a hash",
        "ends with a colon:",
        "it's \"quoted\" and 'single'",
        "back\\slash and \\U0001F916",
        "two\nlines",
        "  leading and trailing  ",
        "tab\there",
        "[not, a, list]",
        "{not: a map}",
        "*alias &anchor !tag",
        "émoji 🤖 and 日本語",
    ];
    for title in tricky {
        let edited = append_agent(
            &fixture("edit/rich.yaml"),
            &AgentEntry {
                title: Some(title.to_owned()),
                ..entry()
            },
        )
        .unwrap_or_else(|error| panic!("{title:?}: {error}"));
        let config = parse(&edited).unwrap();
        assert_eq!(config.agents.last().unwrap().title, title, "{edited}");
    }
}

#[test]
fn crlf_files_stay_crlf() {
    let original = fixture("edit/rich.yaml").replace('\n', "\r\n");
    let edited = append_agent(&original, &entry()).unwrap();
    assert_eq!(
        edited.matches('\n').count(),
        edited.matches("\r\n").count(),
        "mixed line endings:\n{edited:?}"
    );
}

#[test]
fn a_file_without_a_final_newline_is_handled() {
    let original = fixture("edit/rich.yaml").trim_end().to_owned();
    let edited = append_agent(&original, &entry()).unwrap();
    assert_eq!(names(&edited).len(), 3);
}

#[test]
fn the_new_entry_follows_the_indentation_of_the_file() {
    for original in [
        "version: 1\nagents:\n    - name: a\n      command: sbx\n      runtime:\n          type: sbx\n          sandbox: a\n",
        "version: 1\nagents:\n- name: a\n  command: sbx\n  runtime:\n    type: sbx\n    sandbox: a\n",
    ] {
        let edited = append_agent(original, &entry()).unwrap();
        assert_eq!(names(&edited), ["a", "antigravity"], "{edited}");
        assert!(edited.starts_with(original), "{edited}");
    }
}

#[test]
fn appending_twice_gives_two_entries() {
    let once = append_agent(&fixture("edit/rich.yaml"), &entry()).unwrap();
    let second = AgentEntry {
        name: "second".into(),
        ..entry()
    };
    let twice = append_agent(&once, &second).unwrap();
    assert_eq!(names(&twice), ["claude", "codex", "antigravity", "second"]);
}

#[test]
fn exotic_yaml_is_left_alone() {
    // Block scalars, an anchor and its alias, a document marker, a comment between entries.
    let original = fixture("edit/exotic.yaml");
    let edited = append_agent(&original, &entry()).unwrap();
    assert_eq!(only_added(&original, &edited).len(), 8, "{edited}");
    let removed = remove_agent(&original, "folded").unwrap();
    assert!(removed.contains("# a real comment"), "{removed}");
    assert!(removed.contains("With a blank line."));
    assert!(!removed.contains("folded text"), "{removed}");
}

#[test]
fn editing_a_file_writes_only_a_valid_result() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    let original = fixture("edit/rich.yaml");
    std::fs::write(&path, &original).unwrap();

    let config = append_agent_to_file(&path, &entry(), &environment()).unwrap();
    assert_eq!(config.agents.len(), 3);
    let written = std::fs::read_to_string(&path).unwrap();
    assert_eq!(only_added(&original, &written).len(), 8);

    let claude = AgentEntry {
        name: "claude".into(),
        ..entry()
    };
    assert!(append_agent_to_file(&path, &claude, &environment()).is_err());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), written);

    let config = remove_agent_from_file(&path, "antigravity", &environment()).unwrap();
    assert_eq!(config.agents.len(), 2);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
}

#[test]
fn editing_a_missing_file_is_a_read_error() {
    let folder = TempDir::new();
    let error =
        remove_agent_from_file(folder.path().join("none.yaml"), "a", &environment()).unwrap_err();
    assert!(matches!(
        error,
        EditError::Config(sidekicks_config::ConfigError::Read { .. })
    ));
}

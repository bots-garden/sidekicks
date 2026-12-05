// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Issue #33: the schema, positions, the EN/FR messages, the rules across entries and the
//! warnings. The cases are those of the Go version (`internal/config/config_test.go`).

mod common;

use std::path::Path;

use common::{PATH, TempDir, environment, fixture, fixtures, parse};
use sidekicks_config::{Config, ConfigError, Environment, Language, Problem, ProblemKind};

/// The problems of an invalid text.
fn problems(text: &str) -> Vec<Problem> {
    match parse(text) {
        Err(ConfigError::Invalid { problems, .. }) => problems,
        other => panic!("not invalid: {other:?}"),
    }
}

/// The problem at `path`.
fn at<'a>(problems: &'a [Problem], path: &str) -> &'a Problem {
    problems
        .iter()
        .find(|problem| problem.path == path)
        .unwrap_or_else(|| panic!("no problem at {path} in {problems:#?}"))
}

/// A text with a few sbx agents, so that the supported ones have a program to find.
fn sbx_agent(name: &str, extra: &str) -> String {
    format!(
        "  - name: {name}\n    command: sbx\n{extra}    runtime:\n      type: sbx\n      sandbox: {name}\n"
    )
}

#[test]
fn the_go_fixtures_give_the_go_verdicts() {
    for name in fixtures("valid") {
        parse(&fixture(&name)).unwrap_or_else(|error| panic!("{name}: {error}"));
    }
    let invalid = fixtures("invalid");
    assert_eq!(invalid.len(), 15);
    for name in invalid {
        let found = problems(&fixture(&name));
        assert!(!found.is_empty(), "{name}");
        for problem in &found {
            // The schema is the validator of record: nothing falls through to the model.
            assert!(
                !matches!(problem.kind, ProblemKind::Syntax { .. }),
                "{name}: {problem:?}"
            );
            assert!(
                problem.line > 0 && problem.column > 0,
                "{name}: {problem:?}"
            );
            for language in [Language::En, Language::Fr] {
                let text = problem.describe(language);
                assert!(!text.contains('{'), "{name}: {text}");
            }
        }
    }
}

/// (name, text, line, path, part of the English message), from the Go test
/// `TestProblemsAreLocatedAndExplained`, plus the kinds it did not cover.
const LOCATED: [(&str, &str, usize, &str, &str); 19] = [
    (
        "unknown key with suggestion",
        "version: 1\nagents:\n  - name: alice\n    comand: mm\n",
        4,
        "agents[0].comand",
        "did you mean \"command\"",
    ),
    (
        "missing key",
        "version: 1\nagents:\n  - name: alice\n",
        3,
        "agents[0]",
        "the key \"command\" is missing",
    ),
    (
        "invalid name",
        "version: 1\nagents:\n  - name: Alice Smith\n    command: mm\n",
        3,
        "agents[0].name",
        "\"Alice Smith\" is not a valid name",
    ),
    (
        "too many hand-offs",
        "version: 1\nlimits:\n  maxAgentHandoffs: 11\nagents: []\n",
        3,
        "limits.maxAgentHandoffs",
        "11 is too large; the maximum is 10",
    ),
    (
        "bad duration",
        "version: 1\nlimits:\n  stopIdleAgentsAfter: dix minutes\nagents: []\n",
        3,
        "limits.stopIdleAgentsAfter",
        "is not a valid duration",
    ),
    (
        "number other than 0 as duration",
        "version: 1\nlimits:\n  stopIdleAgentsAfter: 5\nagents: []\n",
        3,
        "limits.stopIdleAgentsAfter",
        "\"5\" is not a valid duration",
    ),
    (
        "unknown theme",
        "version: 1\nui:\n  theme: blue\nagents: []\n",
        3,
        "ui.theme",
        "choose among: system, light, dark",
    ),
    (
        "wrong version",
        "version: 2\nagents: []\n",
        1,
        "version",
        "only version 1 exists",
    ),
    (
        "container without its name",
        "version: 1\nagents:\n  - name: a\n    command: mm\n    runtime:\n      type: container\n",
        6,
        "agents[0].runtime",
        "the key \"container\" is missing",
    ),
    (
        "key not allowed with local",
        "version: 1\nagents:\n  - name: a\n    command: mm\n    runtime:\n      type: local\n      sandbox: x\n",
        7,
        "agents[0].runtime.sandbox",
        "makes no sense with this runtime type",
    ),
    (
        "duplicate agent",
        "version: 1\nagents:\n  - name: a\n    command: mm\n  - name: a\n    command: mm\n",
        5,
        "agents[1].name",
        "already an agent called \"a\"",
    ),
    (
        "duplicate channel",
        "version: 1\nagents: []\nchannels:\n  - name: x\n  - name: x\n",
        5,
        "channels[1].name",
        "already a channel called \"x\"",
    ),
    (
        "unknown member",
        "version: 1\nagents: []\nchannels:\n  - name: x\n    agents: [bob]\n",
        5,
        "channels[0].agents[0]",
        "no agent is called \"bob\"",
    ),
    (
        "duplicate member",
        "version: 1\nagents: []\nchannels:\n  - name: x\n    agents: [bob, bob]\n",
        5,
        "channels[0].agents",
        "\"bob\" appears twice",
    ),
    (
        "yaml syntax",
        "version: 1\nagents: [\n",
        2,
        "",
        "not valid YAML",
    ),
    (
        "empty afterStop",
        "version: 1\nagents:\n  - name: a\n    command: mm\n    afterStop: []\n",
        5,
        "agents[0].afterStop",
        "the list needs at least one item",
    ),
    (
        "relative workspacePath",
        "version: 1\nagents:\n  - name: a\n    command: sbx\n    runtime:\n      type: sbx\n      sandbox: a\n      workspacePath: work\n",
        8,
        "agents[0].runtime.workspacePath",
        "\"work\" must be an absolute path",
    ),
    (
        "empty agents folder",
        "version: 1\nagentsFolder: \"\"\nagents: []\n",
        2,
        "agentsFolder",
        "the value cannot be empty",
    ),
    (
        "wrong type",
        "version: 1\nagentTools:\n  enabled: yes please\nagents: []\n",
        3,
        "agentTools.enabled",
        "value of the wrong type: boolean expected",
    ),
];

#[test]
fn problems_are_located_and_explained() {
    for (name, text, line, path, message) in LOCATED {
        let found = problems(text);
        let matching = found.iter().any(|problem| {
            problem.line == line
                && problem.path == path
                && problem.message(Language::En).contains(message)
        });
        assert!(
            matching,
            "{name}: no problem at line {line}, {path:?}, containing {message:?} in {found:#?}"
        );
    }
}

#[test]
fn problems_are_in_english_by_default() {
    let found = problems("version: 1\nagents:\n  - name: alice\n    comand: mm\n");
    assert_eq!(
        at(&found, "agents[0].comand").describe(Language::En),
        "line 4 — agents[0].comand: unknown key \"comand\"; did you mean \"command\"?"
    );
}

#[test]
fn the_file_language_is_the_language_of_its_problems() {
    let error =
        parse("version: 1\nui:\n  language: fr\nagents:\n  - name: alice\n    comand: mm\n")
            .unwrap_err();
    let ConfigError::Invalid {
        language, problems, ..
    } = &error
    else {
        panic!("{error}");
    };
    assert_eq!(*language, Language::Fr);
    assert_eq!(
        at(problems, "agents[0].comand").describe(*language),
        "ligne 6 — agents[0].comand : clé inconnue « comand » ; vouliez-vous dire « command » ?"
    );
    assert!(error.to_string().contains("ligne 6 — "), "{error}");
}

#[test]
fn an_unknown_key_is_reported_on_the_key_once_per_key() {
    let found = problems(
        "version: 1\nagents:\n  - name: alice\n    command: mm\n    xyz: 1\n    workspce: .\n",
    );
    let xyz = at(&found, "agents[0].xyz");
    assert_eq!((xyz.line, xyz.column), (5, 5));
    assert_eq!(
        xyz.kind,
        ProblemKind::UnknownKey {
            key: "xyz".into(),
            suggestion: None
        }
    );
    let workspace = at(&found, "agents[0].workspce");
    assert_eq!(workspace.line, 6);
    assert!(
        workspace
            .message(Language::En)
            .ends_with("did you mean \"workspace\"?")
    );
}

#[test]
fn a_misspelt_lifecycle_key_suggests_the_right_one_on_its_line() {
    let found = problems(
        "version: 1\nagents:\n  - name: milo\n    command: sh\n    runtime:\n      type: sbx\n      sandbox: milo-sbx\n      lifecycle:\n        crate: [sbx]\n",
    );
    let problem = at(&found, "agents[0].runtime.lifecycle.crate");
    assert_eq!((problem.line, problem.column), (9, 9));
    assert!(problem.message(Language::En).contains("\"create\""));
}

#[test]
fn problems_come_in_the_order_of_the_file() {
    let found =
        problems("version: 3\nui:\n  theme: blue\nlimits:\n  maxRunningAgents: 0\nagents: []\n");
    let lines: Vec<usize> = found.iter().map(|problem| problem.line).collect();
    assert_eq!(lines, [1, 3, 5]);
    assert!(
        found[2]
            .message(Language::En)
            .contains("0 is too small; the minimum is 1")
    );
}

#[test]
fn a_syntax_error_has_its_line_in_the_default_language() {
    let error = parse("ui:\n  language: fr\nagents: [\n").unwrap_err();
    let [problem] = error.problems() else {
        panic!("{error}");
    };
    assert_eq!(problem.line, 3);
    assert!(
        problem
            .describe(Language::En)
            .starts_with("line 3 — the file is not valid YAML: ")
    );
}

#[test]
fn unsupported_runtimes_are_warnings_on_their_agent() {
    let text = format!(
        "version: 1\nagents:\n  - name: old\n    command: mm\n  - name: box\n    command: docker\n    runtime:\n      type: container\n      container: box\n  - name: here\n    command: mm\n    runtime:\n      type: local\n{}",
        sbx_agent("good", "")
    );
    let environment = Environment::default().with_path("/no/such/folder");
    let config = Config::parse(text, Path::new(PATH), &environment).unwrap();
    let kinds: Vec<(&str, &ProblemKind)> = config
        .warnings
        .iter()
        .map(|warning| (warning.path.as_str(), &warning.kind))
        .collect();
    assert_eq!(
        kinds,
        [
            (
                "agents[0].name",
                &ProblemKind::UnsupportedDefaultRuntime {
                    agent: "old".into()
                }
            ),
            (
                "agents[1].runtime.type",
                &ProblemKind::UnsupportedRuntime {
                    agent: "box".into(),
                    runtime: "container".into()
                }
            ),
            (
                "agents[2].runtime.type",
                &ProblemKind::UnsupportedRuntime {
                    agent: "here".into(),
                    runtime: "local".into()
                }
            ),
            (
                "agents[3].command",
                &ProblemKind::CommandNotFound {
                    command: "sbx".into(),
                    agent: "good".into()
                }
            ),
        ]
    );
    assert!(config.warnings.iter().all(Problem::is_warning));
    assert_eq!(config.warnings[1].line, 8);
    assert!(config.warnings[1].describe(Language::Fr).starts_with(
        "ligne 8 — agents[1].runtime.type : l'agent « box » utilise le runtime « container »"
    ));
    assert!(config.agent("good").unwrap().is_supported());
}

#[cfg(unix)]
#[test]
fn a_program_found_in_the_path_is_no_warning() {
    use std::os::unix::fs::PermissionsExt;

    let bin = TempDir::new();
    let sbx = bin.path().join("sbx");
    std::fs::write(&sbx, "#!/bin/sh\n").unwrap();
    std::fs::set_permissions(&sbx, std::fs::Permissions::from_mode(0o755)).unwrap();
    let text = format!(
        "version: 1\nagents:\n{}",
        sbx_agent("milo", "    afterStop: [./scripts/unload.sh, milo]\n")
    );
    let environment = environment().with_path(bin.path());
    let config = Config::parse(text, Path::new(PATH), &environment).unwrap();
    let [warning] = &config.warnings[..] else {
        panic!(
            "only the afterStop program is missing: {:#?}",
            config.warnings
        );
    };
    assert_eq!(
        (warning.path.as_str(), warning.line),
        ("agents[0].afterStop", 5)
    );
    assert!(warning.message(Language::En).starts_with(
        "the command \"/home/me/team/scripts/unload.sh\" of agent \"milo\" cannot be found"
    ));

    // A file that is not executable is not a program.
    std::fs::set_permissions(&sbx, std::fs::Permissions::from_mode(0o644)).unwrap();
    let config = Config::parse(
        format!("version: 1\nagents:\n{}", sbx_agent("milo", "")),
        Path::new(PATH),
        &environment,
    )
    .unwrap();
    assert_eq!(config.warnings.len(), 1, "{:#?}", config.warnings);
}

#[test]
fn an_unknown_tool_is_only_a_warning() {
    let config = parse(
        "version: 1\nagentTools:\n  offer:\n    - memory_pressure\n    - memory\nagents: []\n",
    )
    .unwrap();
    let [warning] = &config.warnings[..] else {
        panic!("{:#?}", config.warnings);
    };
    assert_eq!(
        (warning.path.as_str(), warning.line),
        ("agentTools.offer[1]", 5)
    );
    assert!(
        warning
            .message(Language::En)
            .starts_with("no tool is called \"memory\"; the tools are: memory_pressure, ")
    );
}

#[test]
fn an_unknown_logo_is_a_warning() {
    let text = format!(
        "version: 1\nagents:\n{}{}",
        sbx_agent("claude", "    icon: logo:claude\n"),
        sbx_agent("codex", "    icon: logo:nope\n")
    );
    let environment = Environment::default().with_path("/no/such/folder");
    let config = Config::parse(text, Path::new(PATH), &environment).unwrap();
    let logos: Vec<&Problem> = config
        .warnings
        .iter()
        .filter(|warning| matches!(warning.kind, ProblemKind::UnknownLogo { .. }))
        .collect();
    let [logo] = &logos[..] else {
        panic!("{:#?}", config.warnings);
    };
    assert_eq!((logo.path.as_str(), logo.line), ("agents[1].icon", 11));
    assert!(logo.message(Language::En).contains("no logo \"nope\""));
}

#[test]
fn the_schema_is_the_one_of_the_go_version_unchanged() {
    let copy = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("schema/config.schema.json"),
    )
    .unwrap();
    assert_eq!(copy, sidekicks_config::SCHEMA);
    assert!(copy.contains(
        "\"$id\": \"https://git.rickub.com/bots-garden/sidekicks/schema/config.schema.json\""
    ));
}

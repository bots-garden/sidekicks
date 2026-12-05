//! The checks of issue #22: editing, schema validation with lines, a strict model.

use std::fs;

use yaml_probe::edit::{AgentEntry, append_agent, remove_agent};
use yaml_probe::model;
use yaml_probe::validate::validate;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/fixtures/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn files(dir: &str) -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(format!("{}/fixtures/{dir}", env!("CARGO_MANIFEST_DIR")))
            .unwrap()
            .map(|e| format!("{dir}/{}", e.unwrap().file_name().to_string_lossy()))
            .collect();
    names.sort();
    names
}

fn entry() -> AgentEntry {
    AgentEntry {
        name: "antigravity".into(),
        title: Some("Antigravity 🚀".into()),
        icon: Some("🚀".into()),
        command: "sbx".into(),
        args: ["exec", "-i", "antigravity", "agy", "acp"]
            .map(String::from)
            .to_vec(),
        sandbox: Some("antigravity".into()),
    }
}

/// `original` is a subsequence of `edited` line by line, i.e. nothing else was touched.
fn only_added(original: &str, edited: &str) -> Vec<String> {
    let mut added = Vec::new();
    let mut original = original.lines().peekable();
    for line in edited.lines() {
        if original.peek() == Some(&line) {
            original.next();
        } else {
            added.push(line.to_string());
        }
    }
    assert!(
        original.peek().is_none(),
        "a line of the original was changed or lost: {:?}",
        original.peek()
    );
    added
}

// ---- 1. appending keeps comments, order and quoting; emoji are not escaped

#[test]
fn appending_changes_nothing_but_the_new_entry() {
    let original = read("edit/rich.yaml");
    let edited = append_agent(&original, &entry()).unwrap();
    let added = only_added(&original, &edited);
    assert_eq!(added.len(), 8, "{added:#?}");
    assert!(
        edited.contains("title: Antigravity 🚀"),
        "emoji must not be escaped:\n{edited}"
    );
    assert!(!edited.contains("\\U"));
    // The comments, the quotes and the flow lists of the existing entries are intact.
    assert!(edited.contains("# Sidekicks configuration — edited by hand, keep my comments!"));
    assert!(edited.contains("title: \"Claude 🤖\""));
    assert!(edited.contains("description: 'Writes: \"texts\" and code'"));
    assert!(edited.contains("sandbox: claude   # created by sbx env create"));
    assert!(edited.contains("agents: [claude, codex]   # everybody"));
    assert!(validate(&edited).is_empty(), "{:?}", validate(&edited));
}

#[test]
fn an_empty_flow_list_becomes_a_block_list() {
    let edited = append_agent(&read("edit/empty-agents.yaml"), &entry()).unwrap();
    assert!(
        edited.contains("agents:\n  - name: antigravity"),
        "{edited}"
    );
    assert!(edited.contains("# no agent yet"));
    assert!(validate(&edited).is_empty());
}

#[test]
fn a_missing_agents_key_is_created() {
    let edited = append_agent(&read("edit/no-agents.yaml"), &entry()).unwrap();
    assert!(
        edited.contains("agents:\n  - name: antigravity"),
        "{edited}"
    );
    assert!(validate(&edited).is_empty());
}

#[test]
fn unsupported_agents_of_a_go_era_file_are_left_byte_for_byte() {
    // valid/runtimes.yaml holds local, container and sbx agents with lifecycles.
    let original = read("valid/runtimes.yaml");
    let edited = append_agent(&original, &entry()).unwrap();
    let added = only_added(&original, &edited);
    assert_eq!(added.len(), 8, "{added:#?}");
    assert!(validate(&edited).is_empty());
}

#[test]
fn removing_an_agent_takes_its_name_out_of_the_channels() {
    let original = read("edit/rich.yaml");
    let edited = remove_agent(&original, "claude").unwrap();
    assert!(!edited.contains("name: claude"));
    assert!(edited.contains("agents: [codex]   # everybody"), "{edited}");
    assert!(validate(&edited).is_empty(), "{:?}", validate(&edited));
    assert!(remove_agent(&original, "nobody").is_err());
}

#[test]
fn removing_the_last_agent_leaves_a_valid_file() {
    let edited = remove_agent(&read("edit/single.yaml"), "solo").unwrap();
    assert!(validate(&edited).is_empty(), "{edited}");
    assert!(model::parse(&edited).unwrap().agents.is_empty());
}

/// Known difference with the Go version (yaml.v3 attaches a head comment to its node):
/// the comment above a removed entry stays.
#[test]
fn the_comment_above_a_removed_entry_stays() {
    let edited = remove_agent(&read("edit/rich.yaml"), "claude").unwrap();
    assert!(edited.contains("# The Claude agent"));
}

// ---- 2. schema validation, with a line and a key

#[test]
fn every_valid_file_of_the_go_version_passes() {
    for file in files("valid") {
        assert!(
            validate(&read(&file)).is_empty(),
            "{file}: {:?}",
            validate(&read(&file))
        );
    }
}

#[test]
fn every_invalid_file_of_the_go_version_is_reported_with_a_position() {
    for file in files("invalid") {
        let problems = validate(&read(&file));
        assert!(!problems.is_empty(), "{file} was accepted");
        assert!(
            problems.iter().all(|p| p.line >= 1 && p.column >= 1),
            "{file}: {problems:?}"
        );
    }
}

#[test]
fn problems_name_the_line_the_key_and_a_hint() {
    let at = |file: &str| validate(&read(file));

    let unknown = at("invalid/unknown-key.yaml");
    assert_eq!((unknown[0].line, unknown[0].column), (5, 5));
    assert_eq!(unknown[0].path, "/agents/0/comand");
    assert_eq!(unknown[0].hint.as_deref(), Some("did you mean `command`?"));

    let duration = at("invalid/bad-duration.yaml");
    assert_eq!(
        (duration[0].line, duration[0].path.as_str()),
        (3, "/limits/stopIdleAgentsAfter")
    );

    let missing = at("invalid/agent-without-command.yaml");
    assert_eq!(
        (missing[0].line, missing[0].path.as_str()),
        (3, "/agents/0")
    );

    let theme = at("invalid/unknown-theme.yaml");
    assert_eq!((theme[0].line, theme[0].path.as_str()), (3, "/ui/theme"));
}

#[test]
fn a_syntax_error_has_a_position_too() {
    let problems = validate("version: 1\nagents: [unclosed\nchannels: []\n");
    assert_eq!(problems.len(), 1);
    assert!(problems[0].line >= 2, "{problems:?}");
}

/// The schema cannot express a cross-entry rule: unique agent names stay in code (issue #33).
#[test]
fn the_schema_does_not_catch_duplicate_agent_names() {
    let edited = append_agent(
        &read("edit/rich.yaml"),
        &AgentEntry {
            name: "claude".into(),
            ..entry()
        },
    )
    .unwrap();
    assert!(validate(&edited).is_empty());
}

// ---- 3. a strict serde model

#[test]
fn the_model_reads_every_valid_file() {
    for file in files("valid") {
        model::parse(&read(&file)).unwrap_or_else(|e| panic!("{file}: {e}"));
    }
}

#[test]
fn the_model_rejects_an_unknown_key_with_a_position_and_the_allowed_keys() {
    let error = model::parse(&read("invalid/unknown-key.yaml")).unwrap_err();
    let text = error.to_string();
    eprintln!("{text}");
    assert!(text.contains("unknown field `comand`"), "{text}");
    assert!(
        text.contains("`command`"),
        "the allowed keys are listed: {text}"
    );
    let location = error.location().expect("a position");
    assert_eq!(location.line(), 5);
}

#[test]
fn unsupported_runtimes_load_and_are_flagged() {
    let config = model::parse(&read("valid/runtimes.yaml")).unwrap();
    let supported: Vec<(&str, bool)> = config
        .agents
        .iter()
        .map(|a| (a.name.as_str(), a.is_supported()))
        .collect();
    assert_eq!(
        supported,
        [
            ("local-agent", false),
            ("in_container", false),
            ("sandboxed", true),
            ("recreated", true),
            ("composed", false)
        ]
    );
    // Without `runtime` the Go default is local.
    let config = model::parse("version: 1\nagents:\n  - name: a\n    command: mm\n").unwrap();
    assert!(!config.agents[0].is_supported());
}

#[test]
fn humantime_reads_the_go_durations_of_the_schema() {
    // The schema pattern accepts `30s`, `10m`, `1h30m`, `1.5h`, `250ms` and a bare `0`.
    use std::time::Duration;
    for (text, expected) in [
        ("30s", Duration::from_secs(30)),
        ("10m", Duration::from_secs(600)),
        ("1h30m", Duration::from_secs(5400)),
        ("1.5h", Duration::from_secs(5400)),
        ("250ms", Duration::from_millis(250)),
        ("0", Duration::ZERO),
    ] {
        assert_eq!(humantime::parse_duration(text), Ok(expected), "{text}");
    }
}

// ---- 4. robustness of yaml-edit on what users type and on other file styles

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
        "",
    ];
    for title in tricky {
        let edited = append_agent(
            &read("edit/rich.yaml"),
            &AgentEntry {
                title: Some(title.to_string()),
                ..entry()
            },
        )
        .unwrap_or_else(|e| panic!("{title:?}: {e}"));
        let config = model::parse(&edited)
            .unwrap_or_else(|e| panic!("{title:?} gave an invalid file: {e}\n{edited}"));
        assert_eq!(
            config.agents.last().unwrap().title.as_deref(),
            Some(title),
            "{title:?}\n{edited}"
        );
    }
}

#[test]
fn crlf_files_stay_crlf() {
    let original = read("edit/rich.yaml").replace('\n', "\r\n");
    let edited = append_agent(&original, &entry()).unwrap();
    assert!(model::parse(&edited).is_ok());
    assert_eq!(
        edited.matches('\n').count(),
        edited.matches("\r\n").count(),
        "mixed line endings:\n{edited:?}"
    );
}

#[test]
fn a_file_without_a_final_newline_is_handled() {
    let original = read("edit/rich.yaml").trim_end().to_string();
    let edited = append_agent(&original, &entry()).unwrap();
    assert!(validate(&edited).is_empty(), "{edited}");
}

#[test]
fn the_new_entry_follows_the_indentation_of_the_file() {
    let four = "version: 1\nagents:\n    - name: a\n      command: sbx\n      runtime:\n          type: sbx\n          sandbox: a\n";
    let edited = append_agent(four, &entry()).unwrap();
    assert!(validate(&edited).is_empty(), "{edited}");
    eprintln!("--- 4 spaces:\n{edited}");

    let flush = "version: 1\nagents:\n- name: a\n  command: sbx\n  runtime:\n    type: sbx\n    sandbox: a\n";
    let edited = append_agent(flush, &entry()).unwrap();
    assert!(validate(&edited).is_empty(), "{edited}");
    eprintln!("--- list flush with the key:\n{edited}");
}

#[test]
fn appending_twice_gives_two_entries() {
    let once = append_agent(&read("edit/rich.yaml"), &entry()).unwrap();
    let twice = append_agent(
        &once,
        &AgentEntry {
            name: "second".into(),
            ..entry()
        },
    )
    .unwrap();
    let names: Vec<String> = model::parse(&twice)
        .unwrap()
        .agents
        .into_iter()
        .map(|a| a.name)
        .collect();
    assert_eq!(names, ["claude", "codex", "antigravity", "second"]);
}

#[test]
fn exotic_yaml_is_left_alone() {
    // Block scalars, an anchor and a merge key, a document marker, a comment between entries.
    // `defaults` is not part of the schema, so only the edit is checked here, not the validity.
    let original = read("edit/exotic.yaml");
    let edited = append_agent(&original, &entry()).unwrap();
    assert_eq!(only_added(&original, &edited).len(), 8, "{edited}");
    let removed = remove_agent(&original, "folded").unwrap();
    assert!(
        removed.contains("<<: *defaults") && removed.contains("# a real comment"),
        "{removed}"
    );
    assert!(removed.contains("With a blank line."));
    assert!(!removed.contains("folded text"), "{removed}");
}

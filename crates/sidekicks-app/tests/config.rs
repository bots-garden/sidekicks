// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The configuration service: reloads, `config:changed`, save, open, recent files (#35, #36).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use sidekicks_app::config::{
    AgentEntry, ConfigError, ConfigOptions, ConfigService, Environment, Location, PreferencesStore,
    ProblemKind, RuntimeEntry, Source,
};
use sidekicks_app::events::{ConfigChanged, CoreEvent, Recorder};

const TWO_AGENTS: &str = "\
version: 1
agents:
  - {name: alice, command: mm}
  - {name: bob, command: mm}
channels:
  - {name: general, agents: [alice, bob]}
";

/// A folder of its own under the system's temporary folder, removed when dropped.
struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "sidekicks-app-config-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn file(&self, name: &str, content: &str) -> PathBuf {
        let path = self.0.join(name);
        fs::write(&path, content).unwrap();
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Fixture {
    folder: TempDir,
    path: PathBuf,
    recorder: Arc<Recorder<CoreEvent>>,
    service: Arc<ConfigService>,
}

fn fixture(content: &str, options: ConfigOptions) -> Fixture {
    let folder = TempDir::new();
    let path = folder.file("config.yaml", content);
    let recorder = Arc::new(Recorder::new());
    let location = Location {
        path: path.clone(),
        source: Source::Flag,
    };
    let service = ConfigService::new(location, Environment::default(), recorder.clone(), options);
    Fixture {
        folder,
        path,
        recorder,
        service,
    }
}

fn changes(recorder: &Recorder<CoreEvent>) -> Vec<ConfigChanged> {
    recorder
        .take()
        .into_iter()
        .map(|event| match event {
            CoreEvent::ConfigChanged(changed) => changed,
            other => panic!("unexpected {other:?}"),
        })
        .collect()
}

fn last_change(recorder: &Recorder<CoreEvent>) -> ConfigChanged {
    changes(recorder).pop().expect("a config:changed event")
}

#[test]
fn a_reload_reports_the_agents_and_the_channels() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    assert!(fixture.recorder.is_empty(), "nothing emitted at creation");
    fixture.service.reload();
    let change = last_change(&fixture.recorder);
    assert!(change.valid);
    assert_eq!(change.path, fixture.path.display().to_string());
    assert_eq!(change.agents, ["alice", "bob"]);
    assert_eq!(change.channels, ["general"]);
    assert!(change.problems.is_empty() && change.restart_to_apply.is_empty());
}

#[test]
fn a_broken_file_keeps_the_previous_configuration_and_reports_its_problems() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    fs::write(
        &fixture.path,
        "version: 1\nui: {language: fr}\nagents:\n  - {name: alice, comand: mm}\n",
    )
    .unwrap();
    fixture.service.reload();
    let change = last_change(&fixture.recorder);
    assert!(!change.valid);
    assert_eq!(
        change.agents,
        ["alice", "bob"],
        "the previous configuration"
    );
    assert!(
        change.problems[0].starts_with("line 4"),
        "{:?}",
        change.problems
    );
    assert_eq!(fixture.service.problems()[0].line, 4);
    assert_eq!(fixture.service.config().unwrap().agents.len(), 2);
}

#[test]
fn an_unreadable_file_is_one_problem() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    fs::remove_file(&fixture.path).unwrap();
    fixture.service.reload();
    let change = last_change(&fixture.recorder);
    assert!(!change.valid);
    assert_eq!(change.problems.len(), 1);
}

#[test]
fn only_running_agents_that_changed_are_to_restart() {
    let options = ConfigOptions {
        running: Some(Box::new(|name| name == "alice" || name == "carol")),
        ..ConfigOptions::default()
    };
    let fixture = fixture(TWO_AGENTS, options);
    fs::write(
        &fixture.path,
        TWO_AGENTS
            .replace(
                "{name: alice, command: mm}",
                "{name: alice, command: mm, args: [-v]}",
            )
            .replace(
                "{name: bob, command: mm}",
                "{name: bob, command: mm, args: [-v]}\n  - {name: carol, command: mm}",
            ),
    )
    .unwrap();
    fixture.service.reload();
    assert_eq!(last_change(&fixture.recorder).restart_to_apply, ["alice"]);

    // The tools offered change for every agent.
    let text = fs::read_to_string(&fixture.path).unwrap();
    fs::write(
        &fixture.path,
        text.replace(
            "version: 1\n",
            "version: 1\nagentTools: {offer: [list_agents]}\n",
        ),
    )
    .unwrap();
    fixture.service.reload();
    assert_eq!(
        last_change(&fixture.recorder).restart_to_apply,
        ["alice", "carol"]
    );
}

#[test]
fn check_lists_every_problem_and_the_warnings() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    let problems = fixture
        .service
        .check("version: 1\nagents:\n  - {name: alice, comand: mm}\n");
    let unknown = problems
        .iter()
        .find(|problem| matches!(&problem.kind, ProblemKind::UnknownKey { key, .. } if key == "comand"))
        .expect("the unknown key is reported");
    assert_eq!(unknown.line, 3);
    let warnings = fixture.service.check(TWO_AGENTS);
    assert!(
        warnings
            .iter()
            .all(sidekicks_app::config::Problem::is_warning)
    );
    assert!(fixture.recorder.is_empty(), "checking emits nothing");
}

#[test]
fn an_invalid_text_is_never_saved() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    let error = fixture
        .service
        .save("version: 2\nagents: []\n")
        .unwrap_err();
    assert!(matches!(error, ConfigError::Invalid { .. }));
    assert_eq!(fs::read_to_string(&fixture.path).unwrap(), TWO_AGENTS);
    assert!(fixture.recorder.is_empty());

    let text = "# kept as typed\nversion: 1\nagents: []\n";
    fixture.service.save(text).unwrap();
    assert_eq!(fixture.service.content().unwrap(), text);
    assert_eq!(last_change(&fixture.recorder).agents.len(), 0);
}

#[test]
fn agents_are_added_and_removed_in_place() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    let entry = AgentEntry {
        name: "carol".into(),
        command: "sbx".into(),
        runtime: Some(RuntimeEntry::sbx("carol")),
        ..AgentEntry::default()
    };
    fixture.service.append_agent(&entry).unwrap();
    assert_eq!(
        last_change(&fixture.recorder).agents,
        ["alice", "bob", "carol"]
    );
    assert!(
        fixture.service.append_agent(&entry).is_err(),
        "a second carol"
    );

    fixture.service.remove_agent("alice").unwrap();
    let change = last_change(&fixture.recorder);
    assert_eq!(change.agents, ["bob", "carol"]);
    assert!(fixture.service.content().unwrap().contains("agents: [bob]"));
}

#[test]
fn opening_another_file_switches_and_remembers_it() {
    let preferences_folder = TempDir::new();
    let options = ConfigOptions {
        preferences: Some(PreferencesStore::new(
            preferences_folder.0.join("preferences.json"),
        )),
        ..ConfigOptions::default()
    };
    let fixture = fixture(TWO_AGENTS, options);
    let other = fixture.folder.file(
        "other.yaml",
        "version: 1\nagents:\n  - {name: zoe, command: mm}\n",
    );

    fixture.service.open(&other).unwrap();
    let change = last_change(&fixture.recorder);
    assert_eq!(change.agents, ["zoe"]);
    assert_eq!(fixture.service.location().path, other);
    assert_eq!(fixture.service.location().source, Source::LastOpened);
    assert_eq!(fixture.service.recent(), std::slice::from_ref(&other));

    let broken = fixture.folder.file("broken.yaml", "version: [\n");
    fixture.service.open(&broken).unwrap();
    let change = last_change(&fixture.recorder);
    assert!(!change.valid);
    assert!(
        change.agents.is_empty(),
        "nothing of the other file is in use"
    );
    assert_eq!(fixture.service.recent(), [broken, other]);
}

#[test]
fn without_preferences_nothing_is_recent() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    assert_eq!(fixture.service.recent().len(), 0);
}

fn wait_for_change(recorder: &Recorder<CoreEvent>) -> ConfigChanged {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        if let Some(change) = changes(recorder).pop() {
            return change;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    panic!("no config:changed within 10 s");
}

#[test]
fn a_watched_file_is_reloaded_on_save() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    fixture.service.watch().unwrap();
    fs::write(
        &fixture.path,
        "version: 1\nagents:\n  - {name: dave, command: mm}\n",
    )
    .unwrap();
    assert_eq!(wait_for_change(&fixture.recorder).agents, ["dave"]);
}

#[test]
fn an_opened_file_is_watched_in_place_of_the_previous_one() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    fixture.service.watch().unwrap();
    let other = fixture
        .folder
        .file("other.yaml", "version: 1\nagents: []\n");
    fixture.service.open(&other).unwrap();
    fixture.recorder.take();

    fs::write(
        &other,
        "version: 1\nagents:\n  - {name: erin, command: mm}\n",
    )
    .unwrap();
    assert_eq!(wait_for_change(&fixture.recorder).agents, ["erin"]);
}

#[test]
fn the_service_can_go_while_watching() {
    let fixture = fixture(TWO_AGENTS, ConfigOptions::default());
    fixture.service.watch().unwrap();
    let path: &Path = &fixture.path;
    let service = Arc::clone(&fixture.service);
    drop(fixture.service);
    drop(service);
    fs::write(path, "version: 1\nagents: []\n").unwrap();
}

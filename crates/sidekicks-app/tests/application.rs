// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The application put together (#170): the agent manager created from the configuration,
//! following its reloads, stopped when another file is opened and on quit; "restart to apply"
//! for a running agent whose definition changes. Fake agents only: a launcher with no process,
//! and the testkit's fake ACP agent behind a fake `sbx` found through the login `PATH`.

mod common;

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::TempDir;
use futures::future::BoxFuture;
use sidekicks_acp::{AgentError, SessionId};
use sidekicks_agents::{AgentProcess, Launcher, LogSink, Spawn};
use sidekicks_app::agents::AgentService;
use sidekicks_app::application::{Application, Wiring, acp_launcher};
use sidekicks_app::config::{Environment, Location, Source};
use sidekicks_app::events::{AgentStatus, ConfigChanged, CoreEvent, Recorder};
use sidekicks_config::Agent;
use sidekicks_testkit::{FakeCommands, fake_agent};

const TWO_AGENTS: &str = "\
version: 1
agents:
  - {name: alice, title: Alice, command: sbx, runtime: {type: sbx, sandbox: alice}}
  - {name: bob, command: sbx, runtime: {type: sbx, sandbox: bob}}
";

/// What the fake agents did, in order: `alice started`, `alice stopped`.
type Journal = Arc<Mutex<Vec<String>>>;

struct Process {
    name: String,
    journal: Journal,
}

impl AgentProcess for Process {
    fn cancel(&self, _session: &SessionId) {}

    fn stop(self: Arc<Self>) -> BoxFuture<'static, ()> {
        self.journal
            .lock()
            .unwrap()
            .push(format!("{} stopped", self.name));
        Box::pin(async {})
    }
}

/// Starts at once, and notes the `PATH` each agent was given.
#[derive(Default)]
struct Fake {
    journal: Journal,
    paths: Arc<Mutex<Vec<Option<String>>>>,
}

impl Launcher for Fake {
    type Process = Process;

    fn launch(
        &self,
        agent: &Agent,
        _log: LogSink,
    ) -> BoxFuture<'static, Result<Process, AgentError>> {
        self.paths
            .lock()
            .unwrap()
            .push(agent.env.get("PATH").cloned());
        let process = Process {
            name: agent.name.clone(),
            journal: self.journal.clone(),
        };
        self.journal
            .lock()
            .unwrap()
            .push(format!("{} started", agent.name));
        Box::pin(async { Ok(process) })
    }
}

/// The spawner of the tests: the current runtime, reachable from the watcher's thread too.
fn spawn() -> Spawn {
    let handle = tokio::runtime::Handle::current();
    Arc::new(move |task| {
        handle.spawn(task);
    })
}

struct Fixture<L: Launcher> {
    folder: TempDir,
    path: PathBuf,
    recorder: Arc<Recorder<CoreEvent>>,
    application: Application<L>,
}

fn start_with<L: Launcher>(content: &str, launcher: L, environment: Environment) -> Fixture<L> {
    let folder = TempDir::new("application");
    let path = folder.file("config.yaml", content);
    let recorder = Arc::new(Recorder::new());
    let location = Location {
        path: path.clone(),
        source: Source::Flag,
    };
    let wiring = Wiring {
        launcher,
        emitter: recorder.clone(),
        spawn: spawn(),
    };
    let application = Application::start(location, environment, None, wiring);
    Fixture {
        folder,
        path,
        recorder,
        application,
    }
}

fn start(content: &str) -> (Fixture<Fake>, Journal) {
    let launcher = Fake::default();
    let journal = launcher.journal.clone();
    let fixture = start_with(content, launcher, Environment::default());
    (fixture, journal)
}

fn names<L: Launcher>(fixture: &Fixture<L>) -> Vec<String> {
    let agents = fixture.application.agents().agents();
    agents.into_iter().map(|agent| agent.name).collect()
}

fn status<L: Launcher>(fixture: &Fixture<L>, name: &str) -> AgentStatus {
    let agents = fixture.application.agents().agents();
    agents
        .into_iter()
        .find(|agent| agent.name == name)
        .map(|agent| agent.status)
        .expect("a known agent")
}

fn changes(recorder: &Recorder<CoreEvent>) -> Vec<ConfigChanged> {
    recorder
        .all()
        .into_iter()
        .filter_map(|event| match event {
            CoreEvent::ConfigChanged(changed) => Some(changed),
            _ => None,
        })
        .collect()
}

/// Waits (10 s at most) for `done`.
async fn until(what: &str, done: impl Fn() -> bool) {
    for _ in 0..500 {
        if done() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("not within 10 s: {what}");
}

#[tokio::test]
async fn the_agents_come_from_the_configuration_and_nothing_starts_by_itself() {
    let (fixture, journal) = start(TWO_AGENTS);
    assert_eq!(names(&fixture), ["alice", "bob"]);
    let agents = fixture.application.agents().agents();
    assert_eq!(agents[0].title, "Alice");
    assert_eq!(status(&fixture, "alice"), AgentStatus::Stopped);
    assert_eq!(journal.lock().unwrap().len(), 0);
    fixture.application.shutdown().await;
}

#[tokio::test]
async fn a_change_to_a_running_agent_is_restart_to_apply_and_a_new_agent_is_listed() {
    let (fixture, _journal) = start(TWO_AGENTS);
    fixture.application.manager().start("alice").await.unwrap();
    let changed = TWO_AGENTS
        .replace("sandbox: alice}", "sandbox: alice-2}")
        .replace("sandbox: bob}", "sandbox: bob-2}")
        + "  - {name: carol, command: sbx, runtime: {type: sbx, sandbox: carol}}\n";

    fixture.application.config().save(&changed).unwrap();
    let change = changes(&fixture.recorder).pop().expect("config:changed");
    assert_eq!(change.restart_to_apply, ["alice"], "bob is not running");
    assert_eq!(names(&fixture), ["alice", "bob", "carol"]);
    assert_eq!(
        status(&fixture, "alice"),
        AgentStatus::Ready,
        "kept running"
    );
    fixture.application.shutdown().await;
}

#[tokio::test]
async fn an_outside_edit_reconfigures_the_agents() {
    let (fixture, journal) = start(TWO_AGENTS);
    fixture.application.manager().start("bob").await.unwrap();
    fs::write(
        &fixture.path,
        "version: 1\nagents:\n  - {name: dave, command: sbx, runtime: {type: sbx, sandbox: dave}}\n",
    )
    .unwrap();
    until("dave listed", || names(&fixture) == ["dave"]).await;
    until("bob stopped", || {
        journal.lock().unwrap().contains(&"bob stopped".to_owned())
    })
    .await;
    assert_eq!(changes(&fixture.recorder).pop().unwrap().agents, ["dave"]);
    fixture.application.shutdown().await;
}

#[tokio::test]
async fn opening_another_configuration_stops_the_agents_of_the_previous_one() {
    let (fixture, journal) = start(TWO_AGENTS);
    fixture.application.manager().start("alice").await.unwrap();
    fixture.application.manager().start("bob").await.unwrap();
    let other = fixture.folder.file(
        "other.yaml",
        "version: 1\nagents:\n  - {name: alice, command: sbx, runtime: {type: sbx, sandbox: alice}}\n",
    );

    fixture.application.config().open(&other).unwrap();
    assert_eq!(names(&fixture), ["alice"]);
    assert_eq!(status(&fixture, "alice"), AgentStatus::Stopped);
    until("both stopped", || {
        let journal = journal.lock().unwrap();
        ["alice stopped", "bob stopped"]
            .iter()
            .all(|entry| journal.contains(&(*entry).to_owned()))
    })
    .await;
    let change = changes(&fixture.recorder).pop().unwrap();
    assert_eq!(change.restart_to_apply, Vec::<String>::new());
    fixture.application.shutdown().await;
}

#[tokio::test]
async fn opening_a_broken_configuration_leaves_no_agent() {
    let (fixture, _journal) = start(TWO_AGENTS);
    fixture.application.manager().start("alice").await.unwrap();
    let broken = fixture
        .folder
        .file("broken.yaml", "version: 1\nagents: 3\n");
    fixture.application.config().open(&broken).unwrap();
    assert_eq!(names(&fixture), Vec::<String>::new());
    fixture.application.shutdown().await;
}

#[tokio::test]
async fn shutdown_stops_every_agent() {
    let (fixture, journal) = start(TWO_AGENTS);
    fixture.application.manager().start("alice").await.unwrap();
    fixture.application.shutdown().await;
    assert_eq!(status(&fixture, "alice"), AgentStatus::Stopped);
    assert!(
        journal
            .lock()
            .unwrap()
            .contains(&"alice stopped".to_owned())
    );
}

#[tokio::test]
async fn agents_start_with_the_path_of_the_environment_unless_they_set_one() {
    let launcher = Fake::default();
    let paths = launcher.paths.clone();
    let content = format!(
        "{TWO_AGENTS}  - {{name: carol, command: sbx, env: {{PATH: /mine}}, runtime: {{type: sbx, sandbox: carol}}}}\n"
    );
    let environment = Environment::default().with_path("/login/bin:/usr/bin");
    let fixture = start_with(&content, launcher, environment);
    fixture.application.manager().start("alice").await.unwrap();
    fixture.application.manager().start("carol").await.unwrap();
    assert_eq!(
        *paths.lock().unwrap(),
        [
            Some("/login/bin:/usr/bin".to_owned()),
            Some("/mine".to_owned())
        ]
    );
    fixture.application.shutdown().await;
}

#[tokio::test]
async fn a_real_agent_behind_a_fake_sbx_is_found_through_the_login_path() {
    let commands = FakeCommands::new().script("sbx", &format!("exec '{}'", fake_agent().display()));
    let environment = Environment::default().with_path(commands.path());
    let fixture = start_with(TWO_AGENTS, acp_launcher(spawn()), environment);
    fixture.application.manager().start("alice").await.unwrap();
    assert_eq!(status(&fixture, "alice"), AgentStatus::Ready);
    fixture.application.shutdown().await;
    assert_eq!(status(&fixture, "alice"), AgentStatus::Stopped);
    assert_eq!(commands.calls(), ["sbx "]);
}

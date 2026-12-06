// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! `ManagerAgents` over a real manager and a fake launcher (no process at all).

use std::path::Path;
use std::sync::Arc;

use futures::future::BoxFuture;
use sidekicks_acp::{AgentError, SessionId};
use sidekicks_agents::{AgentProcess, Launcher, LogSink, Manager, Options, Spawn};
use sidekicks_app::agents::{AgentService, ManagerAgents};
use sidekicks_app::events::{AgentLog, AgentStatus, CoreEvent, EventName, Recorder};
use sidekicks_config::{Agent, Config, Environment};

struct Idle;

impl AgentProcess for Idle {
    fn cancel(&self, _session: &SessionId) {}
    fn stop(self: Arc<Self>) -> BoxFuture<'static, ()> {
        Box::pin(async {})
    }
}

/// Starts at once and writes one line on its standard error.
struct Instant;

impl Launcher for Instant {
    type Process = Idle;
    fn launch(&self, agent: &Agent, log: LogSink) -> BoxFuture<'static, Result<Idle, AgentError>> {
        log(format!("{} listening", agent.name));
        Box::pin(async { Ok(Idle) })
    }
}

const CONFIG: &str = "version: 1
agents:
  - name: alice
    title: Alice the analyst
    icon: logo:claude
    description: Reads the code.
    command: sbx
    runtime: {type: sbx, sandbox: alice}
  - name: old
    command: mm
";

fn service() -> (ManagerAgents<Instant>, Arc<Recorder<CoreEvent>>) {
    let config = Config::parse(
        CONFIG,
        Path::new("/team/config.yaml"),
        &Environment::default(),
    )
    .expect("a valid configuration");
    let events = Arc::new(Recorder::new());
    let spawn: Spawn = Arc::new(|task| {
        tokio::spawn(task);
    });
    let manager = Manager::new(
        &config.agents,
        Options::from_config(&config),
        Instant,
        events.clone(),
        spawn.clone(),
    );
    (ManagerAgents::new(manager, &config.agents, spawn), events)
}

#[tokio::test(flavor = "current_thread")]
async fn agents_carry_the_configuration_and_the_state() {
    let (service, _events) = service();
    let agents = service.agents();
    let names: Vec<_> = agents.iter().map(|agent| agent.name.as_str()).collect();
    assert_eq!(names, ["alice", "old"]);
    let alice = &agents[0];
    assert_eq!(alice.title, "Alice the analyst");
    assert_eq!(alice.icon.as_deref(), Some("logo:claude"));
    assert_eq!(alice.description.as_deref(), Some("Reads the code."));
    assert_eq!(alice.status, AgentStatus::Stopped);
    assert!(!alice.is_active());
    let old = &agents[1];
    assert_eq!(
        (old.title.as_str(), old.status),
        ("old", AgentStatus::Error)
    );
    assert!(
        old.error
            .as_deref()
            .is_some_and(|text| text.contains("local"))
    );

    service
        .manager()
        .start("alice")
        .await
        .expect("alice starts");
    assert!(service.agents()[0].is_active());
    service.manager().shutdown().await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_log_is_emitted_only_while_it_is_watched() {
    let (service, events) = service();
    service
        .manager()
        .start("alice")
        .await
        .expect("alice starts");
    assert_eq!(events.named(EventName::AgentLog), []);

    let watching = service.watch_log("alice").expect("alice exists");
    assert_eq!(watching.backlog(), ["alice listening"]);
    service
        .manager()
        .log("alice", "working")
        .expect("alice exists");
    assert_eq!(
        events.named(EventName::AgentLog),
        [CoreEvent::AgentLog(AgentLog::new("alice", "working"))]
    );

    drop(watching);
    service
        .manager()
        .log("alice", "unseen")
        .expect("alice exists");
    assert_eq!(events.named(EventName::AgentLog).len(), 1);
    service.manager().shutdown().await;
}

#[test]
fn an_unknown_agent_has_no_log_to_watch() {
    let (service, _events) = service();
    assert!(service.watch_log("nobody").is_none());
}

/// Lets the tasks spawned so far run.
async fn settle() {
    for _ in 0..10 {
        tokio::task::yield_now().await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn start_stop_and_restart_run_in_the_background() {
    let (service, events) = service();
    service.start("alice");
    settle().await;
    assert_eq!(service.agents()[0].status, AgentStatus::Ready);
    service.restart("alice");
    settle().await;
    assert_eq!(service.agents()[0].status, AgentStatus::Ready);
    service.stop("alice");
    settle().await;
    assert_eq!(service.agents()[0].status, AgentStatus::Stopped);
    let states: Vec<_> = events
        .named(EventName::AgentState)
        .into_iter()
        .filter_map(|event| match event {
            CoreEvent::AgentState(state) => Some(state.status),
            _ => None,
        })
        .collect();
    assert_eq!(
        states,
        [
            AgentStatus::Starting,
            AgentStatus::Ready,
            AgentStatus::Stopped,
            AgentStatus::Starting,
            AgentStatus::Ready,
            AgentStatus::Stopped,
        ]
    );
    service.manager().shutdown().await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_start_of_an_unsupported_agent_changes_nothing() {
    let (service, _events) = service();
    service.start("old");
    settle().await;
    assert_eq!(service.agents()[1].status, AgentStatus::Error);
}

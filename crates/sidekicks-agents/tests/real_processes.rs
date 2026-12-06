// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The manager with real processes and a real clock: the fake ACP agent of `sidekicks-testkit`
//! started directly and through a fake `sbx`, and a real `afterStop` command.

mod common;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::{FakeLauncher, agent, limit, log_events, spawn};
use sidekicks_acp::{
    ClientHandler, PendingAnswer, PermissionAnswer, PermissionRequest, SessionId, Update,
};
use sidekicks_agents::{AcpLauncher, Manager, Options};
use sidekicks_config::{Agent, CommandLine};
use sidekicks_events::{AgentStatus, CoreEvent, Recorder};
use sidekicks_testkit::{FakeCommands, fake_agent, prompts};

/// A handler that refuses every permission and ignores updates.
struct Quiet;

impl ClientHandler for Quiet {
    fn update(&self, _session: &SessionId, _update: Update) {}

    fn request_permission(&self, _request: PermissionRequest) -> PendingAnswer {
        Box::pin(async { PermissionAnswer::Cancelled })
    }
}

fn acp_manager(agents: &[Agent]) -> (Manager<AcpLauncher>, Arc<Recorder<CoreEvent>>) {
    let recorder = Arc::new(Recorder::new());
    let launcher = AcpLauncher::new(spawn(), |_agent| -> Arc<dyn ClientHandler> {
        Arc::new(Quiet)
    });
    let manager = Manager::new(agents, limit(2), launcher, recorder.clone(), spawn());
    (manager, recorder)
}

fn here() -> PathBuf {
    std::env::current_dir().unwrap()
}

#[tokio::test]
async fn the_fake_agent_starts_answers_and_its_stderr_reaches_the_watched_log() {
    let mut alice = agent("alice");
    alice.command = fake_agent();
    let (manager, recorder) = acp_manager(&[alice]);
    let watch = manager.watch_log("alice").unwrap();

    let lease = manager.acquire("alice").await.unwrap();
    assert_eq!(manager.agents()[0].status, AgentStatus::Busy);
    let session = lease.new_session(&here()).await.unwrap();
    lease.prompt(&session, prompts::STDERR).await.unwrap();
    drop(lease);
    assert_eq!(manager.agents()[0].status, AgentStatus::Ready);

    manager.shutdown().await;
    assert_eq!(manager.agents()[0].status, AgentStatus::Stopped);
    assert!(
        log_events(&recorder)
            .iter()
            .any(|line| line.contains("a line on stderr")),
        "{:?}",
        manager.logs("alice")
    );
    drop(watch);
}

#[tokio::test]
async fn an_agent_is_started_through_sbx_with_its_configured_arguments() {
    let fakes = FakeCommands::new().script("sbx", &format!("exec '{}'", fake_agent().display()));
    let mut alice = agent("alice");
    alice.command = fakes.folder().join("sbx");
    alice.args = [
        "env",
        "exec",
        "-i",
        "-w",
        "/agents/alice",
        "/agents/alice",
        "--",
        "claude-agent-acp",
    ]
    .map(str::to_owned)
    .to_vec();
    let (manager, _recorder) = acp_manager(&[alice]);

    manager.start("alice").await.unwrap();
    assert_eq!(manager.agents()[0].status, AgentStatus::Ready);
    assert_eq!(
        fakes.calls(),
        ["sbx env exec -i -w /agents/alice /agents/alice -- claude-agent-acp"]
    );
    manager.shutdown().await;
}

#[tokio::test]
async fn a_program_that_cannot_start_puts_the_agent_in_the_error_state() {
    let mut alice = agent("alice");
    alice.command = PathBuf::from("/nowhere/sbx");
    let (manager, _recorder) = acp_manager(&[alice]);
    let error = manager.acquire("alice").await.err().unwrap();
    let view = &manager.agents()[0];
    assert_eq!(view.status, AgentStatus::Error);
    assert_eq!(view.error.as_deref(), Some(error.to_string().as_str()));
}

#[tokio::test]
async fn after_stop_runs_in_the_workspace_with_the_env_and_logs_its_output() {
    let workspace =
        std::env::temp_dir().join(format!("sidekicks-after-stop-{}", std::process::id()));
    std::fs::create_dir_all(&workspace).unwrap();
    let workspace = workspace.canonicalize().unwrap();
    let mut alice = agent("alice");
    alice.workspace.clone_from(&workspace);
    alice.env = BTreeMap::from([("MODEL".to_owned(), "qwen".to_owned())]);
    alice.after_stop = Some(CommandLine {
        program: "sh".into(),
        args: ["-c", "pwd; echo \"unload $MODEL\"; echo oops >&2; exit 3"]
            .map(str::to_owned)
            .to_vec(),
    });
    let launcher = RealAfterStop(FakeLauncher::new());
    let recorder = Arc::new(Recorder::new());
    let manager = Manager::new(
        &[alice],
        Options::default(),
        launcher,
        recorder.clone(),
        spawn(),
    );
    let watch = manager.watch_log("alice").unwrap();

    manager.start("alice").await.unwrap();
    manager.shutdown().await;

    let expected = [
        format!("alice afterStop: {}", workspace.display()),
        "alice afterStop: unload qwen".to_owned(),
        "alice afterStop: oops".to_owned(),
        "alice afterStop: exit status: 3".to_owned(),
    ];
    assert_eq!(log_events(&recorder), expected);
    drop(watch);
    let _ = std::fs::remove_dir_all(Path::new(&workspace));
}

/// The fake launcher, with the real `afterStop` (the trait's default).
struct RealAfterStop(FakeLauncher);

impl sidekicks_agents::Launcher for RealAfterStop {
    type Process = common::FakeProcess;

    fn launch(
        &self,
        agent: &Agent,
        log: sidekicks_agents::LogSink,
    ) -> futures::future::BoxFuture<'static, Result<Self::Process, sidekicks_acp::AgentError>> {
        self.0.launch(agent, log)
    }
}

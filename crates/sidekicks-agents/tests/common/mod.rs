// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! A fake launcher with no process at all, for the tests of the manager on a paused clock.

// Each test file is its own crate and uses a part of these helpers: the others are dead there.
#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use futures::channel::oneshot;
use futures::future::BoxFuture;
use sidekicks_acp::{AgentError, SessionId};
use sidekicks_agents::{AgentProcess, Launcher, LogSink, Manager, Options, Spawn};
use sidekicks_config::{Agent, CommandLine, Lifecycle, Runtime, RuntimeKind};
use sidekicks_events::{AgentStatus, CoreEvent, Recorder};
use tokio::time::{Instant, sleep};

/// An `sbx` agent called `name`, with no `afterStop`.
pub(crate) fn agent(name: &str) -> Agent {
    agent_with(name, RuntimeKind::Sbx)
}

/// An agent called `name` with the runtime `kind`.
pub(crate) fn agent_with(name: &str, kind: RuntimeKind) -> Agent {
    let workspace = PathBuf::from(format!("/agents/{name}"));
    Agent {
        name: name.to_owned(),
        title: name.to_owned(),
        icon: None,
        description: None,
        command: "sbx".into(),
        args: Vec::new(),
        env: BTreeMap::new(),
        after_stop: None,
        workspace: workspace.clone(),
        protect: Vec::new(),
        runtime: Runtime {
            kind,
            container: None,
            sandbox: Some(name.to_owned()),
            workspace_path: None,
            lifecycle: Lifecycle {
                folder: workspace,
                create: None,
                stop: None,
                remove: None,
            },
        },
    }
}

/// The same agent, with an `afterStop`.
pub(crate) fn with_after_stop(mut agent: Agent) -> Agent {
    agent.after_stop = Some(CommandLine {
        program: "unload".into(),
        args: vec![agent.name.clone()],
    });
    agent
}

/// How a fake agent behaves.
#[derive(Clone, Debug, Default)]
pub(crate) struct Behaviour {
    /// How long its start takes.
    pub(crate) start: Duration,
    /// Its start fails with this message.
    pub(crate) fail: Option<String>,
    /// How long it takes to stop; `Duration::MAX` never stops (only a kill ends it).
    pub(crate) stop: Duration,
    /// How long its `afterStop` takes.
    pub(crate) after_stop: Duration,
    /// Lines it writes on its standard error when it starts.
    pub(crate) lines: Vec<String>,
}

/// What happened, stamped with the virtual seconds since the launcher was made.
pub(crate) type Journal = Arc<Mutex<Vec<String>>>;

pub(crate) struct FakeLauncher {
    epoch: Instant,
    journal: Journal,
    behaviours: HashMap<String, Behaviour>,
    crashes: Arc<Mutex<HashMap<String, oneshot::Sender<String>>>>,
}

impl FakeLauncher {
    pub(crate) fn new() -> Self {
        Self {
            epoch: Instant::now(),
            journal: Journal::default(),
            behaviours: HashMap::new(),
            crashes: Arc::default(),
        }
    }

    pub(crate) fn behave(mut self, name: &str, behaviour: Behaviour) -> Self {
        self.behaviours.insert(name.to_owned(), behaviour);
        self
    }

    pub(crate) fn journal(&self) -> Journal {
        self.journal.clone()
    }

    /// Makes the running process of `name` exit on its own with `reason`.
    pub(crate) fn crasher(&self) -> Arc<Mutex<HashMap<String, oneshot::Sender<String>>>> {
        self.crashes.clone()
    }
}

fn note(journal: &Journal, epoch: Instant, what: &str) {
    let at = epoch.elapsed().as_secs();
    journal
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(format!("{at}s {what}"));
}

/// The entries of `journal`, without their time.
pub(crate) fn entries(journal: &Journal) -> Vec<String> {
    journal
        .lock()
        .unwrap()
        .iter()
        .map(|entry| entry.split_once(' ').unwrap().1.to_owned())
        .collect()
}

/// The entries of `journal`, with their time.
pub(crate) fn timed(journal: &Journal) -> Vec<String> {
    journal.lock().unwrap().clone()
}

pub(crate) struct FakeProcess {
    name: String,
    epoch: Instant,
    journal: Journal,
    stop: Duration,
    ended: Mutex<Option<oneshot::Receiver<String>>>,
}

/// Notes `what` when dropped before [`Unfinished::done`].
struct Unfinished {
    journal: Journal,
    epoch: Instant,
    what: Option<String>,
}

impl Unfinished {
    fn done(mut self) {
        self.what = None;
    }
}

impl Drop for Unfinished {
    fn drop(&mut self) {
        if let Some(what) = self.what.take() {
            note(&self.journal, self.epoch, &what);
        }
    }
}

impl AgentProcess for FakeProcess {
    fn cancel(&self, session: &SessionId) {
        note(
            &self.journal,
            self.epoch,
            &format!("{} cancel {session}", self.name),
        );
    }

    fn stop(self: Arc<Self>) -> BoxFuture<'static, ()> {
        Box::pin(async move {
            let guard = Unfinished {
                journal: self.journal.clone(),
                epoch: self.epoch,
                what: Some(format!("{} killed", self.name)),
            };
            if self.stop == Duration::MAX {
                futures::future::pending::<()>().await;
            }
            sleep(self.stop).await;
            note(&self.journal, self.epoch, &format!("{} stopped", self.name));
            guard.done();
        })
    }

    fn ended(&self) -> Option<BoxFuture<'static, String>> {
        let receiver = self.ended.lock().unwrap().take()?;
        Some(Box::pin(async move {
            match receiver.await {
                Ok(reason) => reason,
                Err(_) => futures::future::pending().await,
            }
        }))
    }
}

impl Launcher for FakeLauncher {
    type Process = FakeProcess;

    fn launch(
        &self,
        agent: &Agent,
        log: LogSink,
    ) -> BoxFuture<'static, Result<FakeProcess, AgentError>> {
        let behaviour = self
            .behaviours
            .get(&agent.name)
            .cloned()
            .unwrap_or_default();
        let (journal, epoch, name) = (self.journal.clone(), self.epoch, agent.name.clone());
        let crashes = self.crashes.clone();
        note(&journal, epoch, &format!("{name} launch"));
        Box::pin(async move {
            for line in &behaviour.lines {
                log(line.clone());
            }
            if behaviour.start == Duration::MAX {
                futures::future::pending::<()>().await;
            }
            sleep(behaviour.start).await;
            if let Some(message) = behaviour.fail {
                return Err(AgentError::Start {
                    program: "sbx".into(),
                    detail: message,
                });
            }
            let (sender, receiver) = oneshot::channel();
            crashes.lock().unwrap().insert(name.clone(), sender);
            note(&journal, epoch, &format!("{name} ready"));
            Ok(FakeProcess {
                name,
                epoch,
                journal,
                stop: behaviour.stop,
                ended: Mutex::new(Some(receiver)),
            })
        })
    }

    fn after_stop(
        &self,
        agent: &Agent,
        _command: &CommandLine,
        log: LogSink,
    ) -> BoxFuture<'static, ()> {
        let delay = self
            .behaviours
            .get(&agent.name)
            .map(|behaviour| behaviour.after_stop)
            .unwrap_or_default();
        let (journal, epoch, name) = (self.journal.clone(), self.epoch, agent.name.clone());
        Box::pin(async move {
            let guard = Unfinished {
                journal: journal.clone(),
                epoch,
                what: Some(format!("{name} afterStop cut")),
            };
            note(&journal, epoch, &format!("{name} afterStop"));
            sleep(delay).await;
            log("afterStop: done".to_owned());
            note(&journal, epoch, &format!("{name} afterStop done"));
            guard.done();
        })
    }
}

/// The spawner of the tests: tokio's.
pub(crate) fn spawn() -> Spawn {
    Arc::new(|task| {
        tokio::spawn(task);
    })
}

/// A manager of `agents` with `options`, its recorder and its journal.
pub(crate) fn manager(
    agents: &[Agent],
    options: Options,
    launcher: FakeLauncher,
) -> (Manager<FakeLauncher>, Arc<Recorder<CoreEvent>>, Journal) {
    let journal = launcher.journal();
    let recorder = Arc::new(Recorder::new());
    let manager = Manager::new(agents, options, launcher, recorder.clone(), spawn());
    (manager, recorder, journal)
}

/// Options with a limit of `max` running agents.
pub(crate) fn limit(max: usize) -> Options {
    Options {
        max_running_agents: max,
        ..Options::default()
    }
}

/// The status of every agent, in order.
pub(crate) fn statuses(manager: &Manager<FakeLauncher>) -> Vec<(String, AgentStatus)> {
    manager
        .agents()
        .into_iter()
        .map(|view| (view.name, view.status))
        .collect()
}

/// The states emitted, as `name status`.
pub(crate) fn states(recorder: &Recorder<CoreEvent>) -> Vec<String> {
    recorder
        .all()
        .into_iter()
        .filter_map(|event| match event {
            CoreEvent::AgentState(state) => Some(format!("{} {:?}", state.agent, state.status)),
            _ => None,
        })
        .collect()
}

/// The `agent:log` lines emitted.
pub(crate) fn log_events(recorder: &Recorder<CoreEvent>) -> Vec<String> {
    recorder
        .all()
        .into_iter()
        .filter_map(|event| match event {
            CoreEvent::AgentLog(log) => Some(format!("{} {}", log.agent, log.line)),
            _ => None,
        })
        .collect()
}

/// Lets the spawned tasks run (on a paused clock, one virtual millisecond).
pub(crate) async fn settle() {
    sleep(Duration::from_millis(1)).await;
}

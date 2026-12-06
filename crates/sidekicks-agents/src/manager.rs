// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Manager`]: owns every agent process.

use std::sync::{Arc, Mutex, PoisonError, Weak};

use sidekicks_config::Agent;
use sidekicks_events::{CoreEvent, Emitter};
use tokio::time::{Instant, sleep, timeout};

use crate::error::{self, ManagerError};
use crate::lease::{Lease, LogWatch, OnExit};
use crate::options::{IDLE_SWEEP, Options};
use crate::process::{AgentProcess, Launcher, Spawn};
use crate::registry::{Attempt, Begin, Finish, Registry, Wanted};
use crate::shared::Shared;
use crate::slot::{AgentView, Retired};

/// Owns the agent processes: starts an agent the first time it is needed, keeps at most
/// [`Options::max_running_agents`] running (stopping the least recently used idle one to make
/// room), stops the ones left idle, and reports every state change as `agent:state`.
///
/// Cloning it is cheap: every clone drives the same agents.
///
/// ```no_run
/// # async fn run(config: sidekicks_config::Config, emitter: std::sync::Arc<dyn sidekicks_events::Emitter<sidekicks_events::CoreEvent>>) -> Result<(), Box<dyn std::error::Error>> {
/// use std::sync::Arc;
/// use sidekicks_agents::{AcpLauncher, Manager, Options, Spawn};
///
/// let spawn: Spawn = Arc::new(|task| { tokio::spawn(task); });
/// let launcher = AcpLauncher::new(spawn.clone(), |_agent| -> Arc<dyn sidekicks_acp::ClientHandler> { todo!() });
/// let manager = Manager::new(&config.agents, Options::from_config(&config), launcher, emitter, spawn);
///
/// let claude = manager.acquire("claude").await?; // started on first use, now busy
/// let session = claude.new_session(&config.agents[0].workspace).await?;
/// let turn = claude.turn(session.clone());
/// claude.prompt(&session, "Hello").await?;
/// drop(turn);
/// drop(claude); // ready again
/// manager.shutdown().await;
/// # Ok(()) }
/// ```
pub struct Manager<L: Launcher> {
    inner: Arc<Inner<L>>,
}

impl<L: Launcher> Clone for Manager<L> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

struct Inner<L: Launcher> {
    shared: Arc<Shared<L::Process>>,
    launcher: L,
    spawn: Spawn,
    /// Replaced by [`Manager::reconfigure`].
    options: Mutex<Options>,
}

impl<L: Launcher> Manager<L> {
    /// A manager for `agents`, all stopped, except the agents whose runtime is not supported:
    /// they are in the error state for good (CLAUDE.md rule 9). Nothing is started yet.
    pub fn new(
        agents: &[Agent],
        options: Options,
        launcher: L,
        emitter: Arc<dyn Emitter<CoreEvent>>,
        spawn: Spawn,
    ) -> Self {
        let registry = Registry::new(
            agents,
            options.max_running_agents,
            options.language,
            Instant::now(),
        );
        Self {
            inner: Arc::new(Inner {
                shared: Arc::new(Shared::new(registry, emitter)),
                launcher,
                spawn,
                options: Mutex::new(options),
            }),
        }
    }

    /// Every agent, in the order of the configuration.
    #[must_use]
    pub fn agents(&self) -> Vec<AgentView> {
        self.inner.shared.lock().views()
    }

    /// The last lines of the log of `name`, oldest first.
    ///
    /// # Errors
    ///
    /// [`ManagerError::UnknownAgent`].
    pub fn logs(&self, name: &str) -> Result<Vec<String>, ManagerError> {
        Ok(self.inner.shared.lock().slot(name)?.lines())
    }

    /// Starts watching the log of `name`: new lines are emitted as `agent:log` until the watch
    /// is dropped.
    ///
    /// # Errors
    ///
    /// [`ManagerError::UnknownAgent`].
    pub fn watch_log(&self, name: &str) -> Result<LogWatch<L::Process>, ManagerError> {
        let lines = self.inner.shared.lock().slot_mut(name)?.watch();
        Ok(LogWatch::new(self.inner.shared.clone(), name, lines))
    }

    /// Adds a line to the log of `name`, for what Sidekicks runs on the agent's behalf.
    ///
    /// # Errors
    ///
    /// [`ManagerError::UnknownAgent`].
    pub fn log(&self, name: &str, line: impl Into<String>) -> Result<(), ManagerError> {
        self.inner.shared.lock().slot(name)?;
        self.inner.shared.log(name, line.into());
        Ok(())
    }

    /// Gives the agent `name`, starting it first if needed (waiting for a start already in
    /// progress); it is `busy` until the lease is dropped.
    ///
    /// # Errors
    ///
    /// Unknown or unsupported agent, limit reached with every running agent busy, failed start,
    /// stop during the start, or the shutdown has begun.
    pub async fn acquire(&self, name: &str) -> Result<Lease<L::Process>, ManagerError> {
        // `obtain` gives a lease whenever one is asked for; the error is never returned.
        self.inner
            .obtain(name, Wanted::Lease)
            .await?
            .ok_or_else(|| ManagerError::StoppedWhileStarting {
                agent: name.to_owned(),
            })
    }

    /// Starts the agent `name` if it is not running, without using it.
    ///
    /// # Errors
    ///
    /// As [`Manager::acquire`].
    pub async fn start(&self, name: &str) -> Result<(), ManagerError> {
        self.inner.obtain(name, Wanted::Start).await.map(drop)
    }

    /// Stops the agent `name`, even if busy, and waits for its process to end (killed after the
    /// grace period); its `afterStop` then runs in the background. A starting agent stops once
    /// its start ends. Stopping a stopped agent does nothing.
    ///
    /// # Errors
    ///
    /// [`ManagerError::UnknownAgent`].
    pub async fn stop(&self, name: &str) -> Result<(), ManagerError> {
        let shared = &self.inner.shared;
        let retired = shared.lock().stop(name, shared.emitter())?;
        if let Some(retired) = retired {
            self.inner.end_then_after_stop_in_background(retired).await;
        }
        Ok(())
    }

    /// Stops then starts the agent `name`, after a crash or a change of its configuration.
    ///
    /// # Errors
    ///
    /// As [`Manager::stop`] and [`Manager::start`].
    pub async fn restart(&self, name: &str) -> Result<(), ManagerError> {
        self.stop(name).await?;
        self.inner
            .shared
            .wait_until(|registry| {
                registry
                    .slot(name)
                    .is_ok_and(|slot| slot.status != sidekicks_events::AgentStatus::Starting)
            })
            .await;
        self.start(name).await
    }

    /// Stops every agent at once, even busy ones, as when another configuration is opened: each
    /// agent is `stopped` when this returns (a starting one once its start ends); the processes
    /// end and their `afterStop` commands run in the background, and [`Manager::shutdown`]
    /// waits for them. Unlike the shutdown, the agents can be started again afterwards.
    pub fn stop_all(&self) {
        let retired = {
            let shared = &self.inner.shared;
            shared.lock().stop_all(shared.emitter())
        };
        for retired in retired {
            self.inner.end_in_background(retired);
        }
    }

    /// Takes a new configuration into account (Go: `Manager.Reconfigure`): `agents` become the
    /// agents of the manager, in their order, with the limits and language of `options`.
    ///
    /// A new agent is added `stopped` (or in the error state when its runtime is not supported);
    /// a removed agent is stopped (in the background, like [`Manager::stop_all`]) and forgotten;
    /// an agent kept takes its new definition at its next start: one running now keeps the
    /// definition it was started with until it is restarted ("restart to apply").
    pub fn reconfigure(&self, agents: &[Agent], options: Options) {
        *self
            .inner
            .options
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = options;
        let removed = {
            let shared = &self.inner.shared;
            shared
                .lock()
                .reconfigure(agents, &options, Instant::now(), shared.emitter())
        };
        for retired in removed {
            self.inner.end_in_background(retired);
        }
        self.inner.shared.notify();
    }

    /// Stops the agents nobody has used for [`Options::stop_idle_agents_after`] and returns
    /// their names.
    pub async fn stop_idle(&self) -> Vec<String> {
        let idle = self
            .inner
            .shared
            .lock()
            .idle(Instant::now(), self.inner.options().stop_idle_agents_after);
        for name in &idle {
            // The names come from the registry: they exist.
            let _ = self.stop(name).await;
        }
        idle
    }

    /// Calls [`Manager::stop_idle`] every 30 seconds, forever: spawn it once, and drop it (or
    /// let the runtime end) to stop it.
    pub async fn run_idle_stop(&self) {
        loop {
            sleep(IDLE_SWEEP).await;
            self.stop_idle().await;
        }
    }

    /// Quits, in the order of ADR 0006: new uses are refused; every tracked turn is cancelled
    /// and given [`Options::grace`] to end; every agent is stopped concurrently (killed after
    /// the grace period); each agent's `afterStop` runs once its own process has ended, bounded
    /// by [`Options::after_stop_timeout`]. Returns when all is done, in at most
    /// `2 × grace + afterStop timeout` (plus a start still in progress).
    pub async fn shutdown(&self) {
        let inner = &self.inner;
        let options = inner.options();
        let in_progress = inner.shared.lock().close();
        for (process, sessions) in &in_progress {
            for session in sessions {
                process.cancel(session);
            }
        }
        drop(in_progress);
        let _ = timeout(options.grace, inner.shared.wait_until(Registry::unused)).await;
        let retired = {
            let shared = &inner.shared;
            shared.lock().stop_all(shared.emitter())
        };
        futures::future::join_all(retired.into_iter().map(|retired| async move {
            inner.end(retired.process, &retired.name).await;
            inner.after_stop(&retired.definition).await;
        }))
        .await;
        let _ = timeout(
            options.start_timeout + options.grace + options.after_stop_timeout,
            inner.shared.wait_until(Registry::settled),
        )
        .await;
    }
}

impl<L: Launcher> Inner<L> {
    /// The limits and delays in force.
    fn options(&self) -> Options {
        *self.options.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Ends the process and runs its `afterStop`, both in the background, counted so the
    /// shutdown can wait for them.
    fn end_in_background(self: &Arc<Self>, retired: Retired<L::Process>) {
        self.shared.lock().background += 1;
        let inner = self.clone();
        (self.spawn)(Box::pin(async move {
            inner.end(retired.process, &retired.name).await;
            inner.after_stop(&retired.definition).await;
            inner.shared.lock().background -= 1;
            inner.shared.notify();
        }));
    }

    /// Gets the agent `name` running (and leased, if `wanted`).
    async fn obtain(
        self: &Arc<Self>,
        name: &str,
        wanted: Wanted,
    ) -> Result<Option<Lease<L::Process>>, ManagerError> {
        loop {
            let begin = {
                let shared = &self.shared;
                shared
                    .lock()
                    .begin(name, wanted, Instant::now(), shared.emitter())?
            };
            match begin {
                Begin::Wait => {
                    self.shared
                        .wait_until(|registry| {
                            registry.slot(name).is_ok_and(|slot| {
                                slot.status != sidekicks_events::AgentStatus::Starting
                            })
                        })
                        .await;
                }
                Begin::Running => return Ok(None),
                Begin::Leased {
                    process,
                    generation,
                } => return Ok(Some(self.lease(name, generation, process))),
                Begin::Launch {
                    definition,
                    generation,
                    evicted,
                } => {
                    for retired in evicted {
                        self.end_then_after_stop_in_background(retired).await;
                    }
                    return self.launch(&definition, generation, wanted).await;
                }
            }
        }
    }

    /// Starts `definition` and records the outcome.
    async fn launch(
        self: &Arc<Self>,
        definition: &Agent,
        generation: u64,
        wanted: Wanted,
    ) -> Result<Option<Lease<L::Process>>, ManagerError> {
        let name = definition.name.as_str();
        let started = timeout(
            self.options().start_timeout,
            self.launcher.launch(definition, self.shared.sink(name)),
        )
        .await;
        let result = match started {
            Ok(Ok(process)) => Ok(process),
            Ok(Err(error)) => Err(error.to_string()),
            Err(_) => Err(error::start_timed_out(self.options().start_timeout)),
        };
        let finish = {
            let shared = &self.shared;
            shared.lock().finish_start(
                name,
                Attempt { generation, wanted },
                result,
                shared.emitter(),
            )
        };
        self.shared.notify();
        match finish? {
            Finish::Failed(message) => Err(ManagerError::StartFailed {
                agent: name.to_owned(),
                message,
            }),
            Finish::StoppedWhileStarting(retired) => {
                self.end_then_after_stop_in_background(retired).await;
                Err(ManagerError::StoppedWhileStarting {
                    agent: name.to_owned(),
                })
            }
            Finish::Ready {
                process,
                generation,
            } => {
                self.watch_for_crash(name, generation, &process);
                Ok((wanted == Wanted::Lease).then(|| self.lease(name, generation, process)))
            }
        }
    }

    fn lease(
        self: &Arc<Self>,
        name: &str,
        generation: u64,
        process: Arc<L::Process>,
    ) -> Lease<L::Process> {
        let inner: Weak<Self> = Arc::downgrade(self);
        let on_exit: OnExit = Arc::new(move |name, generation, reason| {
            if let Some(inner) = inner.upgrade() {
                inner.crashed(name, generation, reason);
            }
        });
        Lease::new(self.shared.clone(), name, generation, process, on_exit)
    }

    /// Ends `process`, giving it the grace period before it is killed.
    async fn end(&self, process: Arc<L::Process>, name: &str) {
        let grace = self.options().grace;
        if timeout(grace, process.stop()).await.is_err() {
            self.shared.log(name, error::killed_after(grace));
        }
    }

    /// Runs the `afterStop` of `definition`, if any, bounded by its timeout.
    async fn after_stop(&self, definition: &Agent) {
        let Some(command) = &definition.after_stop else {
            return;
        };
        let sink = self.shared.sink(&definition.name);
        let run = self.launcher.after_stop(definition, command, sink);
        let limit = self.options().after_stop_timeout;
        if timeout(limit, run).await.is_err() {
            self.shared
                .log(&definition.name, error::after_stop_timed_out(limit));
        }
    }

    /// Ends the process now, then runs its `afterStop` in the background (the shutdown waits
    /// for it).
    async fn end_then_after_stop_in_background(self: &Arc<Self>, retired: Retired<L::Process>) {
        let Retired {
            name,
            definition,
            process,
        } = retired;
        self.end(process, &name).await;
        self.after_stop_in_background(definition);
    }

    /// Runs the `afterStop` of `definition` on the spawner, counted so the shutdown can wait
    /// for it.
    fn after_stop_in_background(self: &Arc<Self>, definition: Box<Agent>) {
        if definition.after_stop.is_none() {
            return;
        }
        self.shared.lock().background += 1;
        let inner = self.clone();
        (self.spawn)(Box::pin(async move {
            inner.after_stop(&definition).await;
            inner.shared.lock().background -= 1;
            inner.shared.notify();
        }));
    }

    /// Notices a process that ends on its own: the error state, then its `afterStop`.
    fn watch_for_crash(self: &Arc<Self>, name: &str, generation: u64, process: &L::Process) {
        let Some(ended) = process.ended() else {
            return;
        };
        let inner: Weak<Self> = Arc::downgrade(self);
        let name = name.to_owned();
        (self.spawn)(Box::pin(async move {
            let reason = ended.await;
            if let Some(inner) = inner.upgrade() {
                inner.crashed(&name, generation, reason);
            }
        }));
    }

    /// The process of generation `generation` of `name` ended on its own (noticed by the
    /// watcher or reported by a lease): the error state with `reason`, then its `afterStop` in
    /// the background. Nothing happens when that process was already stopped or replaced.
    fn crashed(self: &Arc<Self>, name: &str, generation: u64, reason: String) {
        let reason = if reason.is_empty() {
            error::STOPPED_ON_ITS_OWN.to_owned()
        } else {
            reason
        };
        let crashed = {
            let shared = &self.shared;
            shared
                .lock()
                .crashed(name, generation, reason, shared.emitter())
        };
        if let Some(retired) = crashed {
            self.shared.notify();
            let definition = retired.definition;
            drop(retired.process);
            self.after_stop_in_background(definition);
        }
    }
}

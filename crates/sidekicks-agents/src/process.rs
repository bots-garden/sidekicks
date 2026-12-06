// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What the manager needs from the outside world: something that starts an agent
//! ([`Launcher`]), what it gets back ([`AgentProcess`]), and where to run background work
//! ([`Spawn`]). The application plugs in [`AcpLauncher`](crate::AcpLauncher); tests plug in fakes.

use std::sync::Arc;

use futures::future::BoxFuture;
use sidekicks_acp::{AgentError, SessionId, Task};
use sidekicks_config::{Agent, CommandLine};

use crate::after_stop;

/// Runs a task on the application's executor (with tokio: `Arc::new(|task| { tokio::spawn(task); })`).
///
/// The manager never builds a runtime (ADR 0006): it hands its background work (watching an
/// agent, an `afterStop` command after an eviction) to this function.
pub type Spawn = Arc<dyn Fn(Task) + Send + Sync>;

/// Where an agent's standard error lines go: the manager's log of that agent.
pub type LogSink = Arc<dyn Fn(String) + Send + Sync>;

/// A running agent, as the manager sees it.
///
/// [`sidekicks_acp::Connection`] implements it; a test implements it with no process at all.
pub trait AgentProcess: Send + Sync + 'static {
    /// Asks the agent to stop the turn running in `session` (`session/cancel`). Must return at
    /// once; the turn ends on its own afterwards.
    fn cancel(&self, session: &SessionId);

    /// Ends the process and resolves once it has ended. The manager drops the future when the
    /// grace period is over: dropping it must end the process at once (kill).
    ///
    /// Called on the manager's own handle; a [`Lease`](crate::Lease) still held by a
    /// conversation may keep the process alive until it is dropped.
    fn stop(self: Arc<Self>) -> BoxFuture<'static, ()>;

    /// A future that resolves, with the reason, when the process ends on its own (a crash);
    /// `None` when the process cannot tell. The future must not keep the process alive.
    fn ended(&self) -> Option<BoxFuture<'static, String>> {
        None
    }
}

/// Starts agents. The manager calls it the first time an agent is needed.
///
/// ```
/// use std::sync::Arc;
/// use futures::future::BoxFuture;
/// use sidekicks_acp::{AgentError, SessionId};
/// use sidekicks_agents::{AgentProcess, Launcher, LogSink};
/// use sidekicks_config::Agent;
///
/// /// An agent that does nothing, for a test.
/// struct Idle;
/// impl AgentProcess for Idle {
///     fn cancel(&self, _session: &SessionId) {}
///     fn stop(self: Arc<Self>) -> BoxFuture<'static, ()> { Box::pin(async {}) }
/// }
///
/// struct Instant;
/// impl Launcher for Instant {
///     type Process = Idle;
///     fn launch(&self, agent: &Agent, log: LogSink) -> BoxFuture<'static, Result<Idle, AgentError>> {
///         log(format!("{} started", agent.name));
///         Box::pin(async { Ok(Idle) })
///     }
/// }
/// ```
pub trait Launcher: Send + Sync + 'static {
    /// What a start gives back.
    type Process: AgentProcess;

    /// Starts `agent`; its standard error lines go to `log`. The manager bounds the start with
    /// its start timeout.
    ///
    /// # Errors
    ///
    /// The reason the agent could not start, shown in its error state.
    fn launch(
        &self,
        agent: &Agent,
        log: LogSink,
    ) -> BoxFuture<'static, Result<Self::Process, AgentError>>;

    /// Runs `command`, the `afterStop` of `agent`, after its process ended. By default the real
    /// command runs in the agent's workspace with its environment, its output going to `log`
    /// (see [`run_after_stop`](crate::run_after_stop)). The manager bounds it with its
    /// `afterStop` timeout and drops it when that is over.
    fn after_stop(
        &self,
        agent: &Agent,
        command: &CommandLine,
        log: LogSink,
    ) -> BoxFuture<'static, ()> {
        Box::pin(after_stop::run_after_stop(agent, command, log))
    }
}

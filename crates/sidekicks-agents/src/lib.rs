// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Agent processes: lazy start, limit of running agents, idle stop, states and logs.
//!
//! One [`Manager`] owns every agent process. An agent starts the first time it is needed
//! ([`Manager::acquire`]) with the command its configuration writes (for an agent in a sandbox,
//! `sbx env exec -i -w <workspace> <folder> -- <program>`), at most
//! `limits.maxRunningAgents` run at once (the least recently used idle one is stopped to make
//! room; a start is refused only when every running agent is busy), and an agent unused for
//! `limits.stopIdleAgentsAfter` is stopped ([`Manager::run_idle_stop`]). Every change of state
//! is emitted as `agent:state`; standard error lines are kept per agent and emitted as
//! `agent:log` only while a log panel watches them ([`Manager::watch_log`]). Each time an
//! agent's process ends, its `afterStop` command runs in its workspace with its environment.
//! A process that ends on its own (a crash, a kill from outside) is noticed at once
//! ([`AgentProcess::ended`], [`sidekicks_acp::Connection::ended`]) and its agent goes to the
//! error state with the reason; a conversation that gets [`sidekicks_acp::AgentError::Exited`]
//! reports it with [`Lease::report`].
//!
//! Only agents in `sbx` sandboxes are started: the others are listed in the error state, with a
//! message in the interface language ([`unsupported_runtime`]).
//!
//! The way agents are started is injected ([`Launcher`]): the application uses
//! [`AcpLauncher`]; tests use a fake. Timers use `tokio::time`; the manager never builds a
//! runtime and runs its background work on the [`Spawn`] it is given (ADR 0006).
//!
//! ```
//! use std::sync::Arc;
//! use futures::future::BoxFuture;
//! use sidekicks_acp::{AgentError, SessionId};
//! use sidekicks_agents::{AgentProcess, Launcher, LogSink, Manager, Options, Spawn};
//! use sidekicks_config::{Agent, Config, Environment};
//! use sidekicks_events::{AgentStatus, Recorder};
//!
//! struct Fake;
//! impl AgentProcess for Fake {
//!     fn cancel(&self, _session: &SessionId) {}
//!     fn stop(self: Arc<Self>) -> BoxFuture<'static, ()> { Box::pin(async {}) }
//! }
//! struct Instant;
//! impl Launcher for Instant {
//!     type Process = Fake;
//!     fn launch(&self, _agent: &Agent, _log: LogSink) -> BoxFuture<'static, Result<Fake, AgentError>> {
//!         Box::pin(async { Ok(Fake) })
//!     }
//! }
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let text = "version: 1\nagents:\n  - name: alice\n    command: sbx\n    runtime: {type: sbx, sandbox: alice}\n  - name: old\n    command: mm\n";
//! let config = Config::parse(text, std::path::Path::new("/team/config.yaml"), &Environment::default())?;
//! let events = Arc::new(Recorder::new());
//! let spawn: Spawn = Arc::new(|task| { tokio::spawn(task); });
//! let manager = Manager::new(&config.agents, Options::from_config(&config), Instant, events.clone(), spawn);
//!
//! let alice = manager.acquire("alice").await?;
//! assert_eq!(manager.agents()[0].status, AgentStatus::Busy);
//! drop(alice);
//! assert_eq!(manager.agents()[0].status, AgentStatus::Ready);
//! assert_eq!(manager.agents()[1].status, AgentStatus::Error); // `old` is a local agent
//! assert!(manager.acquire("old").await.is_err());
//! manager.shutdown().await;
//! assert_eq!(manager.agents()[0].status, AgentStatus::Stopped);
//! # Ok(()) }
//! ```
//!
//! Go reference: `internal/agents`.

mod acp;
mod after_stop;
mod error;
mod lease;
mod manager;
mod options;
mod process;
mod registry;
mod shared;
mod slot;

pub use acp::{AcpLauncher, HandlerFor, command_of};
pub use after_stop::{AFTER_STOP_PREFIX, run_after_stop};
pub use error::{ManagerError, unsupported_runtime};
pub use lease::{Lease, LogWatch, Turn};
pub use manager::Manager;
pub use options::{AFTER_STOP_TIMEOUT, IDLE_SWEEP, LOG_LINES, Options, START_TIMEOUT, STOP_GRACE};
pub use process::{AgentProcess, Launcher, LogSink, Spawn};
pub use slot::AgentView;

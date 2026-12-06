// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The real launcher: the agent's configured command, spoken to with ACP
//! ([`sidekicks_acp::Connection`]).

use std::sync::Arc;

use futures::future::BoxFuture;
use sidekicks_acp::{
    AgentCommand, AgentError, ClientHandler, Connection, PendingAnswer, PermissionRequest,
    SessionId, Update,
};
use sidekicks_config::Agent;

use crate::process::{AgentProcess, Launcher, LogSink, Spawn};

/// Gives the handler of an agent's updates and permission requests (the conversations' side).
pub type HandlerFor = Arc<dyn Fn(&Agent) -> Arc<dyn ClientHandler> + Send + Sync>;

/// Starts an agent by running its `command` with its `args` and `env` exactly as the
/// configuration writes them (for an agent in a sandbox, `sbx env exec -i -w <workspace>
/// <folder> -- <program>…`, ADR 0003), and connects to it with ACP.
///
/// The standard error lines of the agent go both to the manager's log and to the handler.
pub struct AcpLauncher {
    spawn: Spawn,
    handlers: HandlerFor,
}

impl AcpLauncher {
    /// A launcher whose connections run on `spawn` and report to the handler `handlers` gives
    /// for each agent.
    pub fn new(
        spawn: Spawn,
        handlers: impl Fn(&Agent) -> Arc<dyn ClientHandler> + Send + Sync + 'static,
    ) -> Self {
        Self {
            spawn,
            handlers: Arc::new(handlers),
        }
    }
}

/// The command that starts `agent`: its `command`, `args` and `env` as written.
///
/// ```
/// use std::path::Path;
/// use sidekicks_agents::command_of;
/// use sidekicks_config::{Config, Environment};
///
/// let text = "version: 1\nagents:\n  - name: claude\n    command: sbx\n    args: [env, exec, -i, /agents/claude, --, claude-agent-acp]\n    runtime: {type: sbx, sandbox: claude}\n";
/// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
/// assert_eq!(
///     command_of(&config.agents[0]).to_string(),
///     "sbx env exec -i /agents/claude -- claude-agent-acp"
/// );
/// # Ok::<(), sidekicks_config::ConfigError>(())
/// ```
#[must_use]
pub fn command_of(agent: &Agent) -> AgentCommand {
    agent.env.iter().fold(
        AgentCommand::new(agent.command.display().to_string()).args(agent.args.iter().cloned()),
        |command, (name, value)| command.env(name.clone(), value.clone()),
    )
}

impl Launcher for AcpLauncher {
    type Process = Connection;

    fn launch(
        &self,
        agent: &Agent,
        log: LogSink,
    ) -> BoxFuture<'static, Result<Connection, AgentError>> {
        let command = command_of(agent);
        let handler: Arc<dyn ClientHandler> = Arc::new(Logged {
            inner: (self.handlers)(agent),
            log,
        });
        let spawn = self.spawn.clone();
        Box::pin(async move { Connection::open(&command, handler, move |task| spawn(task)).await })
    }
}

/// Passes everything to the conversations' handler, and the standard error lines to the log too.
struct Logged {
    inner: Arc<dyn ClientHandler>,
    log: LogSink,
}

impl ClientHandler for Logged {
    fn update(&self, session: &SessionId, update: Update) {
        self.inner.update(session, update);
    }

    fn request_permission(&self, request: PermissionRequest) -> PendingAnswer {
        self.inner.request_permission(request)
    }

    fn log(&self, line: &str) {
        (self.log)(line.to_owned());
        self.inner.log(line);
    }
}

impl AgentProcess for Connection {
    fn cancel(&self, session: &SessionId) {
        // An error means the connection is gone: the turn is over anyway.
        let _ = Connection::cancel(self, session);
    }

    /// Closes the connection when the manager holds the last handle; otherwise the connection
    /// closes when the last [`Lease`](crate::Lease) is dropped. `sidekicks-acp` ends the
    /// process group (`SIGTERM`, then `SIGKILL`), also when this future is dropped.
    fn stop(self: Arc<Self>) -> BoxFuture<'static, ()> {
        Box::pin(async move {
            if let Some(connection) = Arc::into_inner(self) {
                // An exit status other than 0 is not a reason to keep the agent.
                let _ = connection.close().await;
            }
        })
    }

    /// [`Connection::ended`]: the exit status and the end of the agent's standard error, in a
    /// sentence for people. It also resolves when the manager stops the agent, which the
    /// manager tells apart.
    fn ended(&self) -> Option<BoxFuture<'static, String>> {
        let ended = Connection::ended(self);
        Some(Box::pin(async move { ended.await.to_string() }))
    }
}

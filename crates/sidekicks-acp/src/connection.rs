// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Connection`]: one running agent, from `initialize` to the end of its process.

use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    CancelNotification, ContentBlock, Implementation, InitializeRequest, NewSessionRequest,
    PromptRequest, RequestPermissionRequest, SessionNotification, TextContent,
};
use agent_client_protocol::{AcpAgent, AcpAgentConfig, Agent, Client, LineDirection};
use futures::FutureExt;
use futures::channel::oneshot;
use futures::future::Shared;

use crate::command::AgentCommand;
use crate::convert;
use crate::error::AgentError;
use crate::types::{AgentInfo, ClientHandler, SessionId, StopReason};
use crate::waits::PermissionWaits;

/// A task to run on the caller's executor: the connection does not choose one (ADR 0006).
pub type Task = Pin<Box<dyn Future<Output = ()> + Send>>;

/// How the background task of a connection ended; filled in when it does.
type Ending = Arc<Mutex<Option<Result<(), agent_client_protocol::Error>>>>;

/// A running agent and its ACP connection.
///
/// Open it with [`Connection::open`], then create sessions and send prompts. One process serves
/// all its sessions (one per channel the agent is a member of): turns of different sessions may
/// run at the same time, and each update reaches [`ClientHandler::update`] with the
/// [`SessionId`] it belongs to. Every method takes `&self`, so a connection shared in an `Arc`
/// can be cancelled while a prompt is awaited. [`close`] ends it
/// gently: the agent's standard input is closed, then its process group gets `SIGTERM`, then
/// `SIGKILL` if it is still there two seconds later. Dropping the connection does the same in
/// the background.
///
/// [`close`]: Connection::close
pub struct Connection {
    to_agent: ConnectionTo<Agent>,
    info: AgentInfo,
    close: Mutex<Option<oneshot::Sender<()>>>,
    ended: Shared<oneshot::Receiver<()>>,
    ending: Ending,
    waits: Arc<PermissionWaits>,
}

impl Connection {
    /// Starts `command`, connects to it and runs the ACP handshake (`initialize`, protocol 1).
    ///
    /// The connection runs in a task handed to `spawn`, which must poll it until it ends (with
    /// tokio: `|task| { tokio::spawn(task); }`). Updates, permission requests and standard error
    /// lines go to `handler`.
    ///
    /// # Errors
    ///
    /// [`AgentError::Start`] when the program cannot be started,
    /// [`AgentError::UnsupportedProtocol`] when it answers another version than 1, and
    /// [`AgentError::Exited`] when it stops during the handshake.
    pub async fn open(
        command: &AgentCommand,
        handler: Arc<dyn ClientHandler>,
        spawn: impl FnOnce(Task),
    ) -> Result<Self, AgentError> {
        let (to_agent_tx, to_agent_rx) = oneshot::channel();
        let (close_tx, close_rx) = oneshot::channel::<()>();
        let (ended_tx, ended_rx) = oneshot::channel::<()>();
        let ended_rx = ended_rx.shared();
        let ending: Ending = Arc::default();
        let waits = Arc::new(PermissionWaits::default());

        spawn(Box::pin(drive(
            command.clone(),
            handler,
            Links {
                to_agent: to_agent_tx,
                close: close_rx,
                ended: ended_tx,
                ending: ending.clone(),
                waits: waits.clone(),
            },
        )));

        let Ok(to_agent) = to_agent_rx.await else {
            // The task ended before connecting: the program did not start.
            let _ = ended_rx.clone().await;
            return Err(start_error(command, &ending));
        };
        let mut connection = Self {
            to_agent,
            info: convert::agent_info(None),
            close: Mutex::new(Some(close_tx)),
            ended: ended_rx,
            ending,
            waits,
        };
        let request = InitializeRequest::new(ProtocolVersion::V1)
            .client_info(Implementation::new("sidekicks", env!("CARGO_PKG_VERSION")));
        match connection.to_agent.send_request(request).block_task().await {
            Ok(answer) => {
                connection.info = convert::agent_info(answer.agent_info);
                Ok(connection)
            }
            Err(error) => Err(connection.fail(&error).await),
        }
    }

    /// Who the agent said it is.
    #[must_use]
    pub fn info(&self) -> &AgentInfo {
        &self.info
    }

    /// Creates a session working in `cwd`. For an agent in a sandbox, `cwd` must be a folder
    /// the sandbox mounts: the agent checks that it exists on its side.
    ///
    /// # Errors
    ///
    /// [`AgentError::Agent`] when the agent refuses, [`AgentError::Exited`] when it stopped.
    pub async fn new_session(&self, cwd: &Path) -> Result<SessionId, AgentError> {
        let request = NewSessionRequest::new(cwd.to_path_buf());
        match self.to_agent.send_request(request).block_task().await {
            Ok(answer) => Ok(convert::session_id(&answer.session_id)),
            Err(error) => Err(self.fail(&error).await),
        }
    }

    /// Sends `text` to `session` and waits for the end of the turn. The answer arrives on the
    /// way through [`ClientHandler::update`]. A turn always ends with a [`StopReason`] or an
    /// [`AgentError`] to show; an agent's failure never panics.
    ///
    /// # Errors
    ///
    /// [`AgentError::Agent`] when the turn ends with an error, [`AgentError::Exited`] when the
    /// agent stopped.
    pub async fn prompt(&self, session: &SessionId, text: &str) -> Result<StopReason, AgentError> {
        let request = PromptRequest::new(
            session.0.clone(),
            vec![ContentBlock::Text(TextContent::new(text))],
        );
        match self.to_agent.send_request(request).block_task().await {
            Ok(answer) => Ok(convert::stop_reason(answer.stop_reason)),
            Err(error) => Err(self.fail(&error).await),
        }
    }

    /// Asks the agent to stop the turn running in `session`; the turn then ends with
    /// [`StopReason::Cancelled`]. Takes `&self`, so it can be called while a prompt is awaited.
    ///
    /// The permission requests of `session` still waiting for the person are answered
    /// [`PermissionAnswer::Cancelled`](crate::PermissionAnswer::Cancelled) at once, as ACP
    /// requires: an agent that waits for that answer before ending the turn ends it. The
    /// futures [`ClientHandler::request_permission`] returned for them are dropped.
    ///
    /// # Errors
    ///
    /// [`AgentError::Exited`] when the connection is gone.
    pub fn cancel(&self, session: &SessionId) -> Result<(), AgentError> {
        let sent = self
            .to_agent
            .send_notification(CancelNotification::new(session.0.clone()))
            .map_err(|error| AgentError::Exited {
                detail: error.to_string(),
            });
        self.waits.cancel(session);
        sent
    }

    /// Ends the connection and waits for the agent's process to end.
    ///
    /// # Errors
    ///
    /// [`AgentError::Exited`] when the agent exited with an error status.
    pub async fn close(self) -> Result<(), AgentError> {
        self.wait_for_end().await;
        match ending_of(&self.ending) {
            Some(Err(error)) => Err(AgentError::Exited {
                detail: error.to_string(),
            }),
            _ => Ok(()),
        }
    }

    /// Turns a failed request into an [`AgentError`]. When the agent's process is ending, the
    /// task's own error (which carries the end of the agent's standard error) is the better
    /// explanation, so it waits for it.
    async fn fail(&self, error: &agent_client_protocol::Error) -> AgentError {
        let text = describe(error);
        if text.contains("ACP protocol version") {
            return AgentError::UnsupportedProtocol { detail: text };
        }
        if is_connection_lost(error) {
            self.wait_for_end().await;
            let detail = match ending_of(&self.ending) {
                Some(Err(ending)) => describe(&ending),
                _ => text,
            };
            return if detail.contains("ACP protocol version") {
                AgentError::UnsupportedProtocol { detail }
            } else {
                AgentError::Exited { detail }
            };
        }
        AgentError::Agent { message: text }
    }

    /// A future that resolves when the agent's process or its connection ends, for whatever
    /// reason: a crash, a process killed from outside, an agent that closed its output, or
    /// [`close`](Connection::close). It resolves with [`AgentError::Exited`], whose detail is
    /// the exit status and the last lines of the agent's standard error when the process
    /// failed. It does not keep the connection alive, and may be asked for several times.
    ///
    /// ```no_run
    /// # async fn watch(agent: &sidekicks_acp::Connection) {
    /// let ended = agent.ended();
    /// // … later, in a task of its own:
    /// let reason = ended.await;
    /// eprintln!("{reason}"); // The agent stopped: Process exited with exit status: 3: …
    /// # }
    /// ```
    pub fn ended(&self) -> impl Future<Output = AgentError> + Send + 'static {
        let (ended, ending) = (self.ended.clone(), self.ending.clone());
        async move {
            let _ = ended.await;
            AgentError::Exited {
                detail: match ending_of(&ending) {
                    Some(Err(error)) => describe(&error),
                    _ => ENDED_CLEANLY.to_owned(),
                },
            }
        }
    }
}

/// The reason given when the connection ended without an error.
const ENDED_CLEANLY: &str = "its process ended";

impl Connection {
    /// Lets the background task end (if it has not already) and waits until it has.
    async fn wait_for_end(&self) {
        lock(&self.close).take();
        let _ = self.ended.clone().await;
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What links the background task to its [`Connection`].
struct Links {
    /// Hands the connection over once connected.
    to_agent: oneshot::Sender<ConnectionTo<Agent>>,
    /// Resolves (or is dropped) when the connection must end.
    close: oneshot::Receiver<()>,
    /// Signalled when the task has ended.
    ended: oneshot::Sender<()>,
    /// How the task ended.
    ending: Ending,
    /// The permission requests waiting for an answer.
    waits: Arc<PermissionWaits>,
}

/// The background task: connects, hands the connection back, then keeps it alive until
/// [`Connection::close`] (or the drop of the [`Connection`]).
async fn drive(command: AgentCommand, handler: Arc<dyn ClientHandler>, links: Links) {
    let Links {
        to_agent: to_agent_tx,
        close: close_rx,
        ended: ended_tx,
        ending,
        waits,
    } = links;
    let (on_update, on_permission, on_log) = (handler.clone(), handler.clone(), handler);
    let config = AcpAgentConfig::new(command.program())
        .args(command.arguments().iter().cloned())
        .envs(command.environment().clone());
    let agent = AcpAgent::new(config).with_debug(move |line, direction| {
        if matches!(direction, LineDirection::Stderr) {
            on_log.log(line);
        }
    });
    let result = Client
        .v1()
        .name("sidekicks")
        .on_receive_notification(
            async move |notification: SessionNotification, _cx| {
                if let Some(update) = convert::update(notification.update) {
                    on_update.update(&convert::session_id(&notification.session_id), update);
                }
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |request: RequestPermissionRequest, responder, cx| {
                // Never wait for the person here: the connection would stop dispatching, and a
                // `session/cancel` sent meanwhile would not get through (ADR 0003). That
                // `session/cancel` answers it "cancelled" (`PermissionWaits`).
                let request = convert::permission_request(request);
                let cancelled = waits.register(request.session.clone());
                let answer = on_permission.request_permission(request);
                cx.spawn(async move {
                    let answer = PermissionWaits::answer(cancelled, answer).await;
                    responder.respond(convert::permission_response(answer))
                })
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(agent, async move |to_agent| {
            let _ = to_agent_tx.send(to_agent);
            // Ends on `close` or when the `Connection` is dropped.
            let _ = close_rx.await;
            Ok(())
        })
        .await;
    *ending.lock().unwrap_or_else(PoisonError::into_inner) = Some(result);
    let _ = ended_tx.send(());
}

fn ending_of(ending: &Ending) -> Option<Result<(), agent_client_protocol::Error>> {
    ending
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

fn start_error(command: &AgentCommand, ending: &Ending) -> AgentError {
    let detail = match ending_of(ending) {
        Some(Err(error)) => describe(&error),
        _ => "it ended at once".to_owned(),
    };
    AgentError::Start {
        program: command.program().to_owned(),
        detail,
    }
}

/// The library's message and, when there is one, its data (an agent's own error text).
fn describe(error: &agent_client_protocol::Error) -> String {
    match &error.data {
        Some(serde_json::Value::String(data)) => data.clone(),
        Some(data) => format!("{} ({data})", error.message),
        None => error.message.clone(),
    }
}

/// Whether a request failed because the connection itself is gone, rather than because the
/// agent answered with an error.
fn is_connection_lost(error: &agent_client_protocol::Error) -> bool {
    let text = error.to_string().to_lowercase();
    ["closed", "connection", "disconnected", "eof"]
        .iter()
        .any(|word| text.contains(word))
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! A fake ACP v1 agent, the test oracle of the client crates.
//!
//! It is built on the agent side of `agent-client-protocol` and scripted by the text of the
//! prompt (see [`sidekicks_testkit::prompts`]). Its start is shaped by environment variables:
//!
//! - `FAKE_VERSION=<n>`: answer `initialize` with protocol version `n` (the crate's agent side
//!   may still normalise it; the wire-level `odd_agent.py` does not);
//! - `FAKE_PID_FILE=<path>`: write the process id there, so a test can check the process ended;
//! - `FAKE_STUBBORN=1`: ignore the end of stdin and `SIGTERM`, so only `SIGKILL` ends it.
//!
//! Each `session/new` opens a new session (`s1`, `s2`…), and `session/cancel` only ends the turn
//! of the session it names, so one process serves several sessions as a real agent does.

use std::collections::HashMap;
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    AgentCapabilities, AvailableCommand, AvailableCommandsUpdate, CancelNotification, ContentBlock,
    ContentChunk, Implementation, InitializeRequest, InitializeResponse, NewSessionRequest,
    NewSessionResponse, PermissionOption, PermissionOptionKind, Plan, PlanEntry, PlanEntryPriority,
    PlanEntryStatus, PromptRequest, PromptResponse, RequestPermissionOutcome,
    RequestPermissionRequest, SessionId, SessionNotification, SessionUpdate, StopReason,
    TextContent, ToolCall, ToolCallId, ToolCallLocation, ToolCallStatus, ToolCallUpdate,
    ToolCallUpdateFields, ToolKind, UsageUpdate,
};
use agent_client_protocol::{Agent, Client, Error, Result, Stdio, UntypedMessage};
use serde_json::json;
use sidekicks_testkit::prompts;
use tokio::sync::Notify;

fn text(text: &str) -> ContentBlock {
    ContentBlock::Text(TextContent::new(text))
}

fn chunk(session: &SessionId, words: &str) -> SessionNotification {
    SessionNotification::new(
        session.clone(),
        SessionUpdate::AgentMessageChunk(ContentChunk::new(text(words))),
    )
}

fn thought(session: &SessionId, words: &str) -> SessionNotification {
    SessionNotification::new(
        session.clone(),
        SessionUpdate::AgentThoughtChunk(ContentChunk::new(text(words))),
    )
}

/// A permission request for an `execute` call of `ls` in `/workspace`, with the four options of
/// mm, in mm's order.
fn permission(session: &SessionId, tool: &str, title: &str) -> RequestPermissionRequest {
    RequestPermissionRequest::new(
        session.clone(),
        ToolCallUpdate::new(
            ToolCallId::new(tool),
            ToolCallUpdateFields::new()
                .title(title)
                .kind(ToolKind::Execute)
                .raw_input(json!({"command": "ls"}))
                .locations(vec![ToolCallLocation::new("/workspace")]),
        ),
        vec![
            PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
            PermissionOption::new(
                "allow_always",
                "Allow always",
                PermissionOptionKind::AllowAlways,
            ),
            PermissionOption::new("reject", "Reject", PermissionOptionKind::RejectOnce),
            PermissionOption::new("never", "Never", PermissionOptionKind::RejectAlways),
        ],
    )
}

/// Asks a permission titled `strict` and waits for its answer, even after `session/cancel`, as a
/// strict ACP agent does: the turn ends `cancelled` only once the client answered so.
async fn strict_permission(session: &SessionId, turn: &ConnectionTo<Client>) -> Result<StopReason> {
    let answer = turn
        .send_request(permission(session, "t3", "strict"))
        .block_task()
        .await?;
    Ok(stop_after(&answer.outcome))
}

/// How a turn ends after a permission answer: `cancelled` when the client answered so.
fn stop_after(outcome: &RequestPermissionOutcome) -> StopReason {
    match outcome {
        RequestPermissionOutcome::Cancelled => StopReason::Cancelled,
        _ => StopReason::EndTurn,
    }
}

fn prompt_text(prompt: &PromptRequest) -> String {
    prompt
        .prompt
        .iter()
        .filter_map(|block| match block {
            ContentBlock::Text(text) => Some(text.text.as_str()),
            _ => None,
        })
        .collect()
}

/// The cancellation signal of each session, by session id.
#[derive(Default)]
struct Cancels(Mutex<HashMap<String, Arc<Notify>>>);

impl Cancels {
    /// The signal of `session`, created on first use.
    fn of(&self, session: &SessionId) -> Arc<Notify> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(session.0.to_string())
            .or_default()
            .clone()
    }
}

fn update(session: &SessionId, update: SessionUpdate) -> SessionNotification {
    SessionNotification::new(session.clone(), update)
}

/// Plays the turn scripted by `words` (see `sidekicks_testkit::prompts`) and returns how it ends.
async fn play(
    words: &str,
    session: &SessionId,
    turn: &ConnectionTo<Client>,
    cancelled: &Notify,
) -> Result<StopReason> {
    match words {
        prompts::ERROR => {
            Err(Error::internal_error().data("exceeded maximum tool call iterations (40)"))
        }
        prompts::CRASH => {
            stderr_line("crashing on purpose");
            std::process::exit(3);
        }
        prompts::CWD => {
            let cwd = std::env::current_dir().expect("a working directory");
            turn.send_notification(chunk(session, &cwd.display().to_string()))?;
            Ok(StopReason::EndTurn)
        }
        prompts::STDERR => {
            stderr_line("a line on stderr");
            Ok(StopReason::EndTurn)
        }
        prompts::SLOW => {
            for word in ["one ", "two ", "three"] {
                tokio::time::sleep(Duration::from_millis(100)).await;
                turn.send_notification(chunk(session, word))?;
            }
            Ok(StopReason::EndTurn)
        }
        prompts::HANG => {
            turn.send_notification(chunk(session, "thinking..."))?;
            cancelled.notified().await;
            Ok(StopReason::Cancelled)
        }
        prompts::PERMISSION_WAIT => {
            let answer = turn
                .send_request(permission(session, "t2", "wait"))
                .block_task();
            tokio::select! {
                () = cancelled.notified() => Ok(StopReason::Cancelled),
                answer = answer => answer.map(|answer| stop_after(&answer.outcome)),
            }
        }
        prompts::PERMISSION_STRICT => strict_permission(session, turn).await,
        _ => full_turn(session, turn).await,
    }
}

/// The default turn: a thought, chunks, an unknown update kind, a plan, a tool call, a
/// permission request whose outcome is echoed, the tool call completed, the plan done, a
/// `usage_update` and an `available_commands_update`.
async fn full_turn(session: &SessionId, turn: &ConnectionTo<Client>) -> Result<StopReason> {
    turn.send_notification(thought(session, "Let me look."))?;
    turn.send_notification(chunk(session, "Hello "))?;
    // A `session/update` kind no client knows yet.
    turn.send_notification(UntypedMessage::new(
        "session/update",
        json!({"sessionId": session.0.as_ref(), "update": {"sessionUpdate": "future_kind", "x": 1}}),
    )?)?;
    turn.send_notification(update(session, plan(PlanEntryStatus::InProgress)))?;
    turn.send_notification(update(
        session,
        SessionUpdate::ToolCall(
            ToolCall::new(ToolCallId::new("t1"), "bash: ls").kind(ToolKind::Execute),
        ),
    ))?;
    let answer = turn
        .send_request(permission(session, "t1", "bash: ls"))
        .block_task()
        .await?;
    turn.send_notification(update(
        session,
        SessionUpdate::ToolCallUpdate(ToolCallUpdate::new(
            ToolCallId::new("t1"),
            ToolCallUpdateFields::new().status(ToolCallStatus::Completed),
        )),
    ))?;
    turn.send_notification(chunk(
        session,
        &format!("world [permission: {:?}]", answer.outcome),
    ))?;
    turn.send_notification(update(session, plan(PlanEntryStatus::Completed)))?;
    turn.send_notification(update(
        session,
        SessionUpdate::UsageUpdate(UsageUpdate::new(53_000, 200_000)),
    ))?;
    turn.send_notification(update(
        session,
        SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(vec![
            AvailableCommand::new("review", "Review the changes"),
        ])),
    ))?;
    Ok(StopReason::EndTurn)
}

/// The plan of the default turn: one step, `List the files`, of high priority.
fn plan(status: PlanEntryStatus) -> SessionUpdate {
    SessionUpdate::Plan(Plan::new(vec![PlanEntry::new(
        "List the files",
        PlanEntryPriority::High,
        status,
    )]))
}

/// A line on the agent's standard error, as a real agent logs.
fn stderr_line(line: &str) {
    let _ = writeln!(std::io::stderr(), "fake-acp-agent: {line}");
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    if let Ok(path) = std::env::var("FAKE_PID_FILE") {
        std::fs::write(path, std::process::id().to_string()).expect("pid file");
    }
    let stubborn = std::env::var("FAKE_STUBBORN").is_ok();
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("a SIGTERM handler");

    let cancels = Arc::new(Cancels::default());
    let on_cancel = cancels.clone();
    let sessions = AtomicUsize::new(0);

    let served = Agent
        .v1()
        .name("fake-acp-agent")
        .on_receive_request(
            async move |initialize: InitializeRequest, responder, _cx| {
                let version = std::env::var("FAKE_VERSION")
                    .ok()
                    .and_then(|version| version.parse::<u16>().ok())
                    .map_or(initialize.protocol_version, ProtocolVersion::from);
                responder.respond(
                    InitializeResponse::new(version)
                        .agent_capabilities(AgentCapabilities::new())
                        .agent_info(Implementation::new("fake-acp-agent", "1.2.3")),
                )
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |_new: NewSessionRequest, responder, _cx| {
                let number = sessions.fetch_add(1, Ordering::SeqCst) + 1;
                responder.respond(NewSessionResponse::new(format!("s{number}")))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_notification(
            async move |cancel: CancelNotification, _cx| {
                on_cancel.of(&cancel.session_id).notify_one();
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |prompt: PromptRequest, responder, cx| {
                let session = prompt.session_id.clone();
                let words = prompt_text(&prompt);
                let cancelled = cancels.of(&session);
                let turn = cx.clone();
                // The handler returns at once and the turn runs in a task, so `session/cancel`
                // is still dispatched while the turn goes on.
                cx.spawn(async move {
                    match play(&words, &session, &turn, &cancelled).await {
                        Ok(stop) => responder.respond(PromptResponse::new(stop)),
                        Err(error) => responder.respond_with_error(error),
                    }
                })
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_to(Stdio::new())
        .await;

    if stubborn {
        // Ignore the end of stdin and SIGTERM: only SIGKILL ends the process.
        loop {
            terminate.recv().await;
        }
    }
    served
}

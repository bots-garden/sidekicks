//! A fake ACP v1 agent used as the test oracle of the spike.
//!
//! Prompts: `boom` ends with a JSON-RPC error, `hang` waits for `session/cancel`, anything
//! else streams two chunks (with an unknown `session/update` kind in between), asks for a
//! permission, calls the client extension `_example/tools` and ends the turn.

use std::sync::Arc;

use acp_probe::ext::{Ping, PingResponse, Tools};
use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::schema::{
    AgentCapabilities, CancelNotification, ContentBlock, ContentChunk, CreateElicitationRequest,
    ElicitationFormMode, ElicitationSchema, ElicitationSessionScope, Implementation,
    InitializeRequest, InitializeResponse, NewSessionRequest, NewSessionResponse, PermissionOption,
    PermissionOptionKind, PromptRequest, PromptResponse, RequestPermissionRequest, SessionId,
    SessionNotification, SessionUpdate, StopReason, TextContent, ToolCallId, ToolCallUpdate,
    ToolCallUpdateFields,
};
use agent_client_protocol::{Agent, Error, JsonRpcRequest, Result, Stdio, UntypedMessage};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::Notify;

/// A method the client has no handler for.
#[derive(Debug, Clone, Serialize, Deserialize, JsonRpcRequest)]
#[request(method = "_example/unknown", response = serde_json::Value)]
struct Unknown {}

fn chunk(session: &SessionId, text: &str) -> SessionNotification {
    SessionNotification::new(
        session.clone(),
        SessionUpdate::AgentMessageChunk(ContentChunk::new(ContentBlock::Text(TextContent::new(
            text,
        )))),
    )
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let cancelled = Arc::new(Notify::new());
    let on_cancel = cancelled.clone();

    Agent
        .v1()
        .name("fake-agent")
        .on_receive_request(
            async move |initialize: InitializeRequest, responder, _cx| {
                // Answer with the version the client asked for, as mm does with 1, unless the
                // test asks for another one.
                let version = std::env::var("FAKE_VERSION")
                    .ok()
                    .and_then(|v| v.parse::<u16>().ok())
                    .map_or(initialize.protocol_version, ProtocolVersion::from);
                responder.respond(
                    InitializeResponse::new(version)
                        .agent_capabilities(AgentCapabilities::new())
                        .agent_info(Implementation::new("fake-agent", "0.0.1")),
                )
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |_new: NewSessionRequest, responder, _cx| {
                responder.respond(NewSessionResponse::new("s1"))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |_ping: Ping, responder, _cx| responder.respond(PingResponse { pong: true }),
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_notification(
            async move |_cancel: CancelNotification, _cx| {
                on_cancel.notify_one();
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |prompt: PromptRequest, responder, cx| {
                let session = prompt.session_id.clone();
                let text = prompt
                    .prompt
                    .iter()
                    .filter_map(|b| match b {
                        ContentBlock::Text(t) => Some(t.text.as_str()),
                        _ => None,
                    })
                    .collect::<String>();
                let cancelled = cancelled.clone();
                let task_cx = cx.clone();
                // The handler returns at once: the turn runs in a task, so that
                // `session/cancel` is still dispatched while the turn is going on.
                cx.spawn(async move {
                    match text.as_str() {
                        "boom" => responder.respond_with_error(Error::internal_error().data(
                            "exceeded maximum tool call iterations (40)",
                        )),
                        "cwd" => {
                            let cwd = std::env::current_dir().unwrap();
                            task_cx.send_notification(chunk(&session, &cwd.display().to_string()))?;
                            responder.respond(PromptResponse::new(StopReason::EndTurn))
                        }
                        "permwait" => {
                            let permission = task_cx
                                .send_request(RequestPermissionRequest::new(
                                    session.clone(),
                                    ToolCallUpdate::new(
                                        ToolCallId::new("t2"),
                                        ToolCallUpdateFields::new().title("wait"),
                                    ),
                                    vec![PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce)],
                                ))
                                .block_task();
                            tokio::select! {
                                () = cancelled.notified() => {
                                    responder.respond(PromptResponse::new(StopReason::Cancelled))
                                }
                                answer = permission => {
                                    answer?;
                                    responder.respond(PromptResponse::new(StopReason::EndTurn))
                                }
                            }
                        }
                        "hang" => {
                            task_cx.send_notification(chunk(&session, "thinking..."))?;
                            cancelled.notified().await;
                            responder.respond(PromptResponse::new(StopReason::Cancelled))
                        }
                        _ => {
                            task_cx.send_notification(chunk(&session, "Hello "))?;
                            // A `session/update` kind that this client does not know.
                            task_cx.send_notification(UntypedMessage::new(
                                "session/update",
                                json!({"sessionId": "s1", "update": {"sessionUpdate": "future_kind", "x": 1}}),
                            )?)?;
                            task_cx.send_notification(chunk(&session, "world"))?;
                            let tools = task_cx
                                .send_request(Tools { name: "list_channels".into() })
                                .block_task()
                                .await?;
                            task_cx.send_notification(chunk(
                                &session,
                                &format!(" [tools: {}]", tools.answer),
                            ))?;
                            let elicitation = task_cx
                                .send_request(CreateElicitationRequest::new(
                                    ElicitationFormMode::new(
                                        ElicitationSessionScope::new(session.clone()),
                                        ElicitationSchema::new().string("name", true),
                                    ),
                                    "Your name?",
                                ))
                                .block_task()
                                .await?;
                            task_cx.send_notification(chunk(&session, &format!(" [elicitation: {:?}]", elicitation.action)))?;
                            let unknown = task_cx.send_request(Unknown {}).block_task().await;
                            task_cx.send_notification(chunk(&session, &format!(" [unknown method: {}]", unknown.unwrap_err())))?;
                            let permission = task_cx
                                .send_request(RequestPermissionRequest::new(
                                    session.clone(),
                                    ToolCallUpdate::new(
                                        ToolCallId::new("t1"),
                                        ToolCallUpdateFields::new().title("bash: ls"),
                                    ),
                                    vec![
                                        PermissionOption::new("allow", "Allow", PermissionOptionKind::AllowOnce),
                                        PermissionOption::new("never", "Never", PermissionOptionKind::RejectAlways),
                                    ],
                                ))
                                .block_task()
                                .await?;
                            task_cx.send_notification(chunk(&session, &format!(" [permission: {:?}]", permission.outcome)))?;
                            responder.respond(PromptResponse::new(StopReason::EndTurn))
                        }
                    }
                })
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_to(Stdio::new())
        .await
}

//! Spike #19: what the `agent-client-protocol` crate gives a Sidekicks client.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    CancelNotification, ContentBlock, CreateElicitationRequest, CreateElicitationResponse,
    ElicitationAcceptAction, ElicitationAction, InitializeRequest, NewSessionRequest,
    PermissionOptionKind, PromptRequest, RequestPermissionOutcome, RequestPermissionRequest,
    RequestPermissionResponse, SelectedPermissionOutcome, SessionNotification, SessionUpdate,
    TextContent,
};
use agent_client_protocol::{AcpAgent, Agent, Client};
use serde_json::json;

/// Extension methods (names start with `_`): the shape `org.mini-me/tools`,
/// `_trust/decision` and elicitation take.
pub mod ext {
    use agent_client_protocol::{JsonRpcRequest, JsonRpcResponse};
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    /// Sent by the client to the agent.
    #[derive(Debug, Clone, Serialize, Deserialize, JsonRpcRequest)]
    #[request(method = "_example/ping", response = PingResponse)]
    pub struct Ping {}

    #[derive(Debug, Clone, Serialize, Deserialize, JsonRpcResponse)]
    pub struct PingResponse {
        pub pong: bool,
    }

    /// Sent by the agent to the client.
    #[derive(Debug, Clone, Serialize, Deserialize, JsonRpcRequest)]
    #[request(method = "_example/tools", response = ToolsResponse)]
    pub struct Tools {
        pub name: String,
    }

    #[derive(Debug, Clone, Serialize, Deserialize, JsonRpcResponse)]
    pub struct ToolsResponse {
        pub answer: Value,
    }
}

/// What the client observed during a run.
#[derive(Debug, Default, Clone)]
pub struct Report {
    pub agent_name: Option<String>,
    pub protocol_version: u16,
    pub chunks: Vec<String>,
    pub permissions: Vec<String>,
    pub tool_calls: Vec<String>,
    pub stop_reason: Option<String>,
    pub ping_ok: Option<bool>,
    pub cancel_stop_reason: Option<String>,
    pub error_turn: Option<String>,
    pub elicitations: Vec<String>,
    /// Ordered facts, to check what happened before what.
    pub events: Vec<&'static str>,
}

impl Report {
    pub fn text(&self) -> String {
        self.chunks.concat()
    }
}

/// How far the scenario goes.
pub enum Scenario {
    /// `initialize`, `session/new`, one prompt: usable against a real agent.
    Smoke(String),
    /// The five checks of the issue, against the fake agent.
    Full,
    /// `initialize`, `session/new` and the prompt `cwd`: the fake agent answers with its real
    /// working directory.
    Cwd,
}

type Shared = Arc<Mutex<Report>>;

async fn wait_for(shared: &Shared, ready: impl Fn(&Report) -> bool) {
    for _ in 0..500 {
        if ready(&shared.lock().unwrap()) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("timeout waiting for the agent");
}

fn prompt(session: &agent_client_protocol::v1::schema::SessionId, text: &str) -> PromptRequest {
    PromptRequest::new(
        session.clone(),
        vec![ContentBlock::Text(TextContent::new(text))],
    )
}

/// Runs a scenario against a command started by the crate (`AcpAgent`): no way to choose its
/// working directory.
pub async fn run(command: &str, scenario: Scenario) -> agent_client_protocol::Result<Report> {
    run_on(AcpAgent::from_args(shell_split(command))?, scenario).await
}

/// Runs a scenario over any transport (`AcpAgent`, `ByteStreams` over a process we started…).
pub async fn run_on(
    agent: impl agent_client_protocol::ConnectTo<Client> + 'static,
    scenario: Scenario,
) -> agent_client_protocol::Result<Report> {
    let report: Shared = Arc::default();
    let (on_update, on_permission, on_tools, on_elicitation) = (
        report.clone(),
        report.clone(),
        report.clone(),
        report.clone(),
    );
    let final_report = report.clone();

    Client
        .v1()
        .name("acp-probe")
        .on_receive_notification(
            async move |n: SessionNotification, _cx| {
                if let SessionUpdate::AgentMessageChunk(c) = n.update
                    && let ContentBlock::Text(t) = c.content
                {
                    on_update.lock().unwrap().chunks.push(t.text);
                }
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |request: RequestPermissionRequest, responder, cx| {
                let title = request.tool_call.fields.title.clone().unwrap_or_default();
                on_permission
                    .lock()
                    .unwrap()
                    .permissions
                    .push(title.clone());
                if title == "wait" {
                    // A dialog the user has not answered yet: the handler returns at once and
                    // the answer is given later, from a task. The connection keeps dispatching.
                    let later = on_permission.clone();
                    return cx.spawn(async move {
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        later.lock().unwrap().events.push("permission-answered");
                        responder.respond(RequestPermissionResponse::new(
                            RequestPermissionOutcome::Cancelled,
                        ))
                    });
                }
                // Choose by `kind`, never by position or name.
                let id = request
                    .options
                    .iter()
                    .find(|o| o.kind == PermissionOptionKind::AllowOnce)
                    .map(|o| o.option_id.clone());
                responder.respond(RequestPermissionResponse::new(match id {
                    Some(id) => {
                        RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(id))
                    }
                    None => RequestPermissionOutcome::Cancelled,
                }))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |request: CreateElicitationRequest, responder, _cx| {
                on_elicitation
                    .lock()
                    .unwrap()
                    .elicitations
                    .push(request.message);
                responder.respond(CreateElicitationResponse::new(ElicitationAction::Accept(
                    ElicitationAcceptAction::new(),
                )))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |tools: ext::Tools, responder, _cx| {
                on_tools.lock().unwrap().tool_calls.push(tools.name);
                responder.respond(ext::ToolsResponse {
                    answer: json!(["general"]),
                })
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(agent, async move |cx: ConnectionTo<Agent>| {
            let init = cx
                .send_request(InitializeRequest::new(ProtocolVersion::V1))
                .block_task()
                .await?;
            {
                let mut r = report.lock().unwrap();
                r.agent_name = init.agent_info.as_ref().map(|i| i.name.clone());
                r.protocol_version = init.protocol_version.as_u16();
            }
            let session = cx
                .send_request(NewSessionRequest::new(session_cwd()))
                .block_task()
                .await?
                .session_id;

            match scenario {
                Scenario::Smoke(text) => {
                    let done = cx
                        .send_request(prompt(&session, &text))
                        .block_task()
                        .await?;
                    report.lock().unwrap().stop_reason = Some(format!("{:?}", done.stop_reason));
                }
                Scenario::Cwd => {
                    cx.send_request(prompt(&session, "cwd"))
                        .block_task()
                        .await?;
                }
                Scenario::Full => {
                    // 1. A turn with streaming, an unknown update kind, a permission
                    //    request and an extension request from the agent.
                    let done = cx
                        .send_request(prompt(&session, "hello"))
                        .block_task()
                        .await?;
                    report.lock().unwrap().stop_reason = Some(format!("{:?}", done.stop_reason));

                    // 2. An extension request from the client.
                    let pong = cx.send_request(ext::Ping {}).block_task().await?;
                    report.lock().unwrap().ping_ok = Some(pong.pong);

                    // 3. A turn that ends with a JSON-RPC error is a normal outcome.
                    let failed = cx.send_request(prompt(&session, "boom")).block_task().await;
                    report.lock().unwrap().error_turn = failed.err().map(|e| e.to_string());

                    // 4. `session/cancel` ends a running turn.
                    let running = cx.send_request(prompt(&session, "hang")).block_task();
                    let cancel = async {
                        wait_for(&report, |r| r.text().contains("thinking...")).await;
                        cx.send_notification(CancelNotification::new(session.clone()))
                    };
                    let (done, sent) = tokio::join!(running, cancel);
                    sent?;
                    report.lock().unwrap().cancel_stop_reason =
                        Some(format!("{:?}", done?.stop_reason));

                    // 5. `session/cancel` is dispatched while a permission request is still
                    //    waiting for the user, and the turn ends before the dialog is answered.
                    let running = async {
                        let done = cx
                            .send_request(prompt(&session, "permwait"))
                            .block_task()
                            .await;
                        report.lock().unwrap().events.push("turn-ended");
                        done
                    };
                    let cancel = async {
                        wait_for(&report, |r| r.permissions.iter().any(|p| p == "wait")).await;
                        cx.send_notification(CancelNotification::new(session.clone()))
                    };
                    let (done, sent) = tokio::join!(running, cancel);
                    sent?;
                    done?;
                    wait_for(&report, |r| r.events.contains(&"permission-answered")).await;
                }
            }
            Ok(())
        })
        .await?;

    let r = final_report.lock().unwrap().clone();
    Ok(r)
}

fn shell_split(command: &str) -> Vec<String> {
    command.split_whitespace().map(String::from).collect()
}

/// The working directory named in `session/new`: `ACP_CWD` when set, the current directory
/// otherwise. With an agent in an `sbx` sandbox it must be a folder the sandbox mounts (the
/// agent's workspace), because the agent checks that it exists on its side.
fn session_cwd() -> std::path::PathBuf {
    std::env::var_os("ACP_CWD")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap())
}

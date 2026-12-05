// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The fakes themselves, driven by the ACP library's own client (not by `sidekicks-acp`, whose
//! tests use these fakes).

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::schema::{
    CancelNotification, ContentBlock, InitializeRequest, NewSessionRequest, PermissionOptionKind,
    PromptRequest, RequestPermissionOutcome, RequestPermissionRequest, RequestPermissionResponse,
    SelectedPermissionOutcome, SessionNotification, SessionUpdate, StopReason, TextContent,
};
use agent_client_protocol::{AcpAgent, Client};
use sidekicks_testkit::{fake_agent, odd_agent, prompts};

#[derive(Default)]
struct Seen {
    text: String,
    updates: Vec<&'static str>,
    permissions: Vec<String>,
    order: Vec<&'static str>,
}

type Shared = Arc<Mutex<Seen>>;

/// Runs one prompt against the fake agent; a permission titled `wait` is answered only after
/// 300 ms, from a task, as a dialog waiting for a person would be.
async fn turn(words: &'static str, cancel_when_asked: bool) -> (Shared, StopReason) {
    let seen: Shared = Arc::default();
    let (on_update, on_permission, report) = (seen.clone(), seen.clone(), seen.clone());
    let agent = AcpAgent::from_args([fake_agent().display().to_string()]).expect("a command");
    let stop = Client
        .v1()
        .on_receive_notification(
            async move |notification: SessionNotification, _cx| {
                let mut seen = on_update.lock().unwrap();
                match notification.update {
                    SessionUpdate::AgentMessageChunk(chunk) => {
                        if let ContentBlock::Text(text) = chunk.content {
                            seen.text.push_str(&text.text);
                        }
                        seen.updates.push("message");
                    }
                    SessionUpdate::AgentThoughtChunk(_) => seen.updates.push("thought"),
                    SessionUpdate::ToolCall(_) => seen.updates.push("tool_call"),
                    SessionUpdate::AvailableCommandsUpdate(_) => seen.updates.push("commands"),
                    _ => seen.updates.push("other"),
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
                    let later = on_permission.clone();
                    return cx.spawn(async move {
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        later.lock().unwrap().order.push("permission answered");
                        responder.respond(RequestPermissionResponse::new(
                            RequestPermissionOutcome::Cancelled,
                        ))
                    });
                }
                let allow = request
                    .options
                    .iter()
                    .find(|option| option.kind == PermissionOptionKind::AllowOnce)
                    .map(|option| option.option_id.clone())
                    .expect("an allow option");
                responder.respond(RequestPermissionResponse::new(
                    RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(allow)),
                ))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(agent, async move |cx| {
            cx.send_request(InitializeRequest::new(ProtocolVersion::V1))
                .block_task()
                .await?;
            let session = cx
                .send_request(NewSessionRequest::new(std::env::temp_dir()))
                .block_task()
                .await?
                .session_id;
            let prompt = PromptRequest::new(
                session.clone(),
                vec![ContentBlock::Text(TextContent::new(words))],
            );
            let running = async {
                let done = cx.send_request(prompt).block_task().await;
                report.lock().unwrap().order.push("turn ended");
                done
            };
            let cancel = async {
                if cancel_when_asked {
                    while report.lock().unwrap().permissions.is_empty() {
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                    cx.send_notification(CancelNotification::new(session.clone()))?;
                }
                Ok::<_, agent_client_protocol::Error>(())
            };
            let (done, sent) = tokio::join!(running, cancel);
            sent?;
            let stop = done?.stop_reason;
            // Let a late answer to the permission arrive before the connection closes.
            tokio::time::sleep(Duration::from_millis(400)).await;
            Ok(stop)
        })
        .await
        .expect("the turn completes");
    (seen, stop)
}

#[tokio::test(flavor = "current_thread")]
async fn the_full_turn_streams_asks_and_announces_commands() {
    let (seen, stop) = turn("hello", false).await;
    let seen = seen.lock().unwrap();
    assert_eq!(stop, StopReason::EndTurn);
    assert!(seen.text.starts_with("Hello world"), "{}", seen.text);
    assert!(seen.text.contains("permission: Selected"), "{}", seen.text);
    assert_eq!(seen.permissions, ["bash: ls"]);
    for kind in ["thought", "message", "tool_call", "commands"] {
        assert!(
            seen.updates.contains(&kind),
            "{kind} missing: {:?}",
            seen.updates
        );
    }
}

#[tokio::test(flavor = "current_thread")]
async fn cancel_ends_the_turn_while_a_permission_is_still_open() {
    let (seen, stop) = turn(prompts::PERMISSION_WAIT, true).await;
    let seen = seen.lock().unwrap();
    assert_eq!(stop, StopReason::Cancelled);
    assert_eq!(seen.order, ["turn ended", "permission answered"]);
}

#[tokio::test(flavor = "current_thread")]
async fn the_slow_prompt_streams_three_chunks() {
    let (seen, stop) = turn(prompts::SLOW, false).await;
    assert_eq!(stop, StopReason::EndTurn);
    assert_eq!(seen.lock().unwrap().text, "one two three");
}

#[test]
fn the_odd_agent_answers_the_version_it_was_given() {
    let command = odd_agent(7);
    let mut agent = Command::new(&command[0])
        .args(&command[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("python3 runs");
    let mut stdin = agent.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":0,"method":"initialize","params":{{"protocolVersion":1}}}}"#
    )
    .unwrap();
    drop(stdin);
    let mut line = String::new();
    BufReader::new(agent.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    agent.wait().unwrap();
    let answer: serde_json::Value = serde_json::from_str(&line).unwrap();
    assert_eq!(answer["result"]["protocolVersion"], 7);
}

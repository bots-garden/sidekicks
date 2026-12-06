// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! `Connection` against the fake agent of `sidekicks-testkit` and the wire-level `odd_agent.py`.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sidekicks_acp::{
    AgentCommand, AgentError, ClientHandler, Command, Connection, PendingAnswer, PermissionAnswer,
    PermissionKind, PermissionRequest, PlanEntry, PlanPriority, PlanStatus, SessionId, StopReason,
    ToolCall, ToolCallUpdate, ToolKind, ToolStatus, Update, Usage,
};
use sidekicks_testkit::{fake_agent, odd_agent, prompts};

/// Keeps what the agent reported. A permission titled `wait` is answered 300 ms later, as a
/// dialog waiting for a person; one titled `strict` is never answered; any other is allowed at
/// once.
#[derive(Default)]
struct Seen {
    updates: Mutex<Vec<Update>>,
    /// Every update with the session it came for.
    routed: Mutex<Vec<(SessionId, Update)>>,
    permissions: Mutex<Vec<PermissionRequest>>,
    logs: Mutex<Vec<String>>,
    order: Arc<Mutex<Vec<&'static str>>>,
}

impl Seen {
    fn text(&self) -> String {
        self.updates
            .lock()
            .unwrap()
            .iter()
            .filter_map(|update| match update {
                Update::Message(text) => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// The answer text streamed for `session` only.
    fn text_of(&self, session: &SessionId) -> String {
        self.routed
            .lock()
            .unwrap()
            .iter()
            .filter_map(|(of, update)| match update {
                Update::Message(text) if of == session => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }
}

impl ClientHandler for Seen {
    fn update(&self, session: &SessionId, update: Update) {
        self.routed
            .lock()
            .unwrap()
            .push((session.clone(), update.clone()));
        self.updates.lock().unwrap().push(update);
    }

    fn request_permission(&self, request: PermissionRequest) -> PendingAnswer {
        self.permissions.lock().unwrap().push(request.clone());
        if request.title == "strict" {
            return Box::pin(std::future::pending());
        }
        if request.title == "wait" {
            let order = self.order.clone();
            return Box::pin(async move {
                tokio::time::sleep(Duration::from_millis(300)).await;
                order.lock().unwrap().push("permission answered");
                PermissionAnswer::Cancelled
            });
        }
        let allow = request
            .options
            .iter()
            .find(|option| option.kind == PermissionKind::AllowOnce)
            .map(|option| option.id.clone());
        Box::pin(
            async move { allow.map_or(PermissionAnswer::Cancelled, PermissionAnswer::Selected) },
        )
    }

    fn log(&self, line: &str) {
        self.logs.lock().unwrap().push(line.to_owned());
    }
}

fn fake() -> AgentCommand {
    AgentCommand::new(fake_agent().display().to_string())
}

fn odd(version: u16) -> AgentCommand {
    let mut parts = odd_agent(version).into_iter();
    AgentCommand::new(parts.next().unwrap()).args(parts)
}

async fn open(command: &AgentCommand) -> (Arc<Connection>, Arc<Seen>) {
    let seen = Arc::new(Seen::default());
    let connection = Connection::open(command, seen.clone(), |task| {
        tokio::spawn(task);
    })
    .await
    .expect("the agent starts");
    (Arc::new(connection), seen)
}

async fn session(connection: &Connection) -> SessionId {
    connection
        .new_session(&std::env::temp_dir())
        .await
        .expect("a session")
}

async fn close(connection: Arc<Connection>) {
    Arc::into_inner(connection)
        .expect("no other handle")
        .close()
        .await
        .expect("a clean close");
}

#[tokio::test]
async fn the_handshake_gives_the_agent_identity() {
    let (connection, _seen) = open(&fake()).await;
    assert_eq!(connection.info().name, "fake-acp-agent");
    assert_eq!(connection.info().version, "1.2.3");
    close(connection).await;
}

#[tokio::test]
async fn a_full_turn_streams_asks_and_ignores_unknown_updates() {
    let (connection, seen) = open(&fake()).await;
    let session = session(&connection).await;
    let stop = connection.prompt(&session, "hello").await.unwrap();
    assert_eq!(stop, StopReason::EndTurn);
    assert!(seen.text().starts_with("Hello world"), "{}", seen.text());
    assert!(seen.text().contains("Selected"), "{}", seen.text());

    let updates = seen.updates.lock().unwrap().clone();
    assert_eq!(updates[0], Update::Thought("Let me look.".into()));
    assert!(updates.contains(&Update::ToolCall(ToolCall {
        kind: ToolKind::Execute,
        ..ToolCall::new("t1", "bash: ls")
    })));
    assert!(updates.contains(&Update::ToolCallUpdate(ToolCallUpdate {
        status: Some(ToolStatus::Completed),
        ..ToolCallUpdate::new("t1")
    })));
    assert!(updates.contains(&Update::Commands(vec![Command {
        name: "review".into(),
        description: "Review the changes".into()
    }])));

    let permissions = seen.permissions.lock().unwrap().clone();
    assert_eq!(permissions.len(), 1);
    let request = &permissions[0];
    assert_eq!(request.title, "bash: ls");
    assert_eq!(request.kind, Some(ToolKind::Execute));
    assert_eq!(request.raw_input.as_deref(), Some(r#"{"command":"ls"}"#));
    assert_eq!(request.input.as_deref(), Some("ls"), "as a person reads it");
    assert_eq!(request.locations, [std::path::PathBuf::from("/workspace")]);
    let kinds: Vec<_> = request.options.iter().map(|option| option.kind).collect();
    assert_eq!(
        kinds,
        [
            PermissionKind::AllowOnce,
            PermissionKind::AllowAlways,
            PermissionKind::RejectOnce,
            PermissionKind::RejectAlways
        ]
    );
    // "Never" is shown before "reject once", and is what a plain "Reject" chooses.
    let shown: Vec<_> = request
        .ordered_options()
        .iter()
        .map(|option| option.id.as_str())
        .collect();
    assert_eq!(shown, ["allow", "allow_always", "never", "reject"]);
    assert_eq!(request.reject_option().unwrap().id, "never");
    close(connection).await;
}

fn plan(status: PlanStatus) -> Update {
    Update::Plan(vec![PlanEntry {
        content: "List the files".into(),
        priority: PlanPriority::High,
        status,
    }])
}

#[tokio::test]
async fn plan_and_usage_updates_are_passed_on_in_order() {
    let (connection, seen) = open(&fake()).await;
    let session = session(&connection).await;
    connection.prompt(&session, "hello").await.unwrap();
    let updates = seen.updates.lock().unwrap().clone();
    let position = |wanted: &Update| updates.iter().position(|update| update == wanted);
    let first = position(&plan(PlanStatus::InProgress)).expect("the plan");
    let done = position(&plan(PlanStatus::Completed)).expect("the plan done");
    let usage = position(&Update::Usage(Usage {
        used: 53_000,
        size: 200_000,
    }))
    .expect("the usage");
    assert!(first < done && done < usage, "{updates:?}");
    close(connection).await;
}

#[tokio::test]
async fn a_turn_ending_with_an_error_gives_the_agent_message() {
    let (connection, _seen) = open(&fake()).await;
    let session = session(&connection).await;
    let error = connection
        .prompt(&session, prompts::ERROR)
        .await
        .unwrap_err();
    assert!(
        matches!(&error, AgentError::Agent { message } if message.contains("maximum tool call iterations")),
        "{error:?}"
    );
    // The connection is still usable after an error turn.
    assert_eq!(
        connection.prompt(&session, prompts::SLOW).await,
        Ok(StopReason::EndTurn)
    );
    close(connection).await;
}

/// Sends `session/cancel` once `ready` holds, while `prompt` runs.
async fn cancel_when(connection: Arc<Connection>, session: SessionId, ready: impl Fn() -> bool) {
    while !ready() {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    connection.cancel(&session).unwrap();
}

#[tokio::test]
async fn cancel_ends_a_running_turn_within_a_second() {
    let (connection, seen) = open(&fake()).await;
    let session = session(&connection).await;
    let cancelled_at = Mutex::new(None);
    let turn = async {
        let stop = connection.prompt(&session, prompts::HANG).await;
        (stop, Instant::now())
    };
    let ((stop, ended_at), ()) = tokio::join!(
        turn,
        cancel_when(connection.clone(), session.clone(), || {
            let ready = seen.text().contains("thinking");
            if ready {
                *cancelled_at.lock().unwrap() = Some(Instant::now());
            }
            ready
        })
    );
    assert_eq!(stop, Ok(StopReason::Cancelled));
    let took = ended_at - cancelled_at.lock().unwrap().expect("cancel was sent");
    assert!(
        took < Duration::from_secs(1),
        "the turn ended {took:?} after cancel"
    );
    close(connection).await;
}

#[tokio::test]
async fn one_process_serves_two_sessions_with_interleaved_turns() {
    let (connection, seen) = open(&fake()).await;
    let first = session(&connection).await;
    let second = session(&connection).await;
    assert_ne!(first, second);
    // Both turns run at the same time on the one connection, their chunks 100 ms apart.
    let (one, two) = tokio::join!(
        connection.prompt(&first, prompts::SLOW),
        connection.prompt(&second, prompts::SLOW)
    );
    assert_eq!(
        (one, two),
        (Ok(StopReason::EndTurn), Ok(StopReason::EndTurn))
    );
    // Each session got its own three chunks, not the other's.
    assert_eq!(seen.text_of(&first), "one two three");
    assert_eq!(seen.text_of(&second), "one two three");
    let sessions: Vec<_> = seen
        .routed
        .lock()
        .unwrap()
        .iter()
        .map(|(of, _)| of.clone())
        .collect();
    let switches = sessions
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .count();
    assert!(
        switches >= 2,
        "the two turns did not interleave: {sessions:?}"
    );
    close(connection).await;
}

#[tokio::test]
async fn cancel_ends_only_the_turn_of_its_session() {
    let (connection, seen) = open(&fake()).await;
    let hanging = session(&connection).await;
    let other = session(&connection).await;
    let (hung, slow, ()) = tokio::join!(
        connection.prompt(&hanging, prompts::HANG),
        connection.prompt(&other, prompts::SLOW),
        cancel_when(connection.clone(), hanging.clone(), || seen
            .text_of(&hanging)
            .contains("thinking"))
    );
    assert_eq!(hung, Ok(StopReason::Cancelled));
    assert_eq!(slow, Ok(StopReason::EndTurn));
    assert_eq!(seen.text_of(&other), "one two three");
    close(connection).await;
}

#[tokio::test]
async fn cancel_gets_through_while_a_permission_waits_for_the_person() {
    let (connection, seen) = open(&fake()).await;
    let session = session(&connection).await;
    let order = seen.order.clone();
    let turn = async {
        let stop = connection.prompt(&session, prompts::PERMISSION_WAIT).await;
        order.lock().unwrap().push("turn ended");
        stop
    };
    let (stop, ()) = tokio::join!(
        turn,
        cancel_when(connection.clone(), session.clone(), || !seen
            .permissions
            .lock()
            .unwrap()
            .is_empty())
    );
    assert_eq!(stop, Ok(StopReason::Cancelled));
    tokio::time::sleep(Duration::from_millis(400)).await;
    // The turn ended at once; the person's late answer was dropped: `cancel` already answered
    // the request "cancelled".
    assert_eq!(*seen.order.lock().unwrap(), ["turn ended"]);
    close(connection).await;
}

#[tokio::test]
async fn cancel_answers_an_open_permission_so_a_strict_agent_ends_its_turn() {
    let (connection, seen) = open(&fake()).await;
    let session = session(&connection).await;
    // The handler never answers a request titled `strict`; only `cancel` can.
    let (stop, ()) = tokio::join!(
        tokio::time::timeout(
            Duration::from_secs(5),
            connection.prompt(&session, prompts::PERMISSION_STRICT)
        ),
        cancel_when(connection.clone(), session.clone(), || !seen
            .permissions
            .lock()
            .unwrap()
            .is_empty())
    );
    assert_eq!(stop, Ok(Ok(StopReason::Cancelled)));
    close(connection).await;
}

#[tokio::test]
async fn standard_error_lines_reach_the_handler() {
    let (connection, seen) = open(&fake()).await;
    let session = session(&connection).await;
    connection.prompt(&session, prompts::STDERR).await.unwrap();
    close(connection).await;
    assert!(
        seen.logs
            .lock()
            .unwrap()
            .iter()
            .any(|line| line.contains("a line on stderr")),
        "{:?}",
        seen.logs.lock().unwrap()
    );
}

#[tokio::test]
async fn an_agent_that_crashes_during_a_turn_gives_an_exited_error() {
    let (connection, _seen) = open(&fake()).await;
    let session = session(&connection).await;
    let error = connection
        .prompt(&session, prompts::CRASH)
        .await
        .unwrap_err();
    assert!(matches!(error, AgentError::Exited { .. }), "{error:?}");
    assert!(
        error.to_string().starts_with("The agent stopped"),
        "{error}"
    );
}

#[tokio::test]
async fn a_program_that_does_not_exist_gives_a_start_error() {
    let seen = Arc::new(Seen::default());
    let command = AgentCommand::new("/nowhere/no-such-agent");
    let error = Connection::open(&command, seen, |task| {
        tokio::spawn(task);
    })
    .await
    .err()
    .expect("an error");
    assert!(
        matches!(&error, AgentError::Start { program, .. } if program == "/nowhere/no-such-agent"),
        "{error:?}"
    );
}

#[tokio::test]
async fn an_agent_answering_protocol_1_works_on_the_wire() {
    let (connection, seen) = open(&odd(1)).await;
    let session = session(&connection).await;
    connection.prompt(&session, "hi").await.unwrap();
    assert_eq!(seen.text(), "odd hello");
    close(connection).await;
}

#[tokio::test]
async fn an_agent_answering_another_protocol_version_is_refused_with_a_plain_message() {
    for version in [0_u16, 2, 3] {
        let seen = Arc::new(Seen::default());
        let error = Connection::open(&odd(version), seen, |task| {
            tokio::spawn(task);
        })
        .await
        .err()
        .expect("refused");
        assert!(
            matches!(error, AgentError::UnsupportedProtocol { .. }),
            "version {version}: {error:?}"
        );
        assert!(error.to_string().contains("version 1"), "{error}");
    }
}

#[tokio::test]
async fn close_ends_an_agent_that_ignores_its_stdin_and_sigterm() {
    let pid_file = std::env::temp_dir().join(format!("fake-acp-agent-{}.pid", std::process::id()));
    let command = fake()
        .env("FAKE_STUBBORN", "1")
        .env("FAKE_PID_FILE", pid_file.display().to_string());
    let (connection, _seen) = open(&command).await;
    let pid = std::fs::read_to_string(&pid_file).expect("the agent wrote its pid");
    let started = Instant::now();
    let _ = Arc::into_inner(connection).unwrap().close().await;
    let took = started.elapsed();
    let alive = std::process::Command::new("kill")
        .args(["-0", pid.trim()])
        .status()
        .unwrap()
        .success();
    let _ = std::fs::remove_file(&pid_file);
    assert!(!alive, "the agent is still running");
    assert!(took < Duration::from_secs(6), "took {took:?}");
}

#[tokio::test]
async fn ended_resolves_with_the_exit_status_and_stderr_of_a_crash() {
    let (connection, _seen) = open(&fake()).await;
    let ended = connection.ended();
    let session = session(&connection).await;
    let _ = connection.prompt(&session, prompts::CRASH).await;
    let reason = tokio::time::timeout(Duration::from_secs(5), ended)
        .await
        .expect("ended resolves");
    let AgentError::Exited { detail } = &reason else {
        panic!("{reason:?}")
    };
    assert!(detail.contains("exit status: 3"), "{detail}");
    assert!(detail.contains("crashing on purpose"), "{detail}");
}

#[tokio::test]
async fn ended_resolves_when_the_process_is_killed_from_outside() {
    let pid_file =
        std::env::temp_dir().join(format!("fake-acp-agent-killed-{}.pid", std::process::id()));
    let command = fake().env("FAKE_PID_FILE", pid_file.display().to_string());
    let (connection, _seen) = open(&command).await;
    // Nobody talks to the agent: only `ended` can notice.
    let ended = connection.ended();
    let pid = std::fs::read_to_string(&pid_file).expect("the agent wrote its pid");
    let _ = std::fs::remove_file(&pid_file);
    std::process::Command::new("kill")
        .args(["-KILL", pid.trim()])
        .status()
        .unwrap();
    let reason = tokio::time::timeout(Duration::from_secs(5), ended)
        .await
        .expect("ended resolves");
    assert!(reason.to_string().contains("SIGKILL"), "{reason}");
    // Asked again, it gives the same reason at once.
    assert_eq!(connection.ended().await, reason);
}

#[tokio::test]
async fn ended_also_resolves_after_close() {
    let (connection, _seen) = open(&fake()).await;
    let ended = connection.ended();
    close(connection).await;
    let reason = tokio::time::timeout(Duration::from_secs(5), ended)
        .await
        .expect("ended resolves");
    assert!(matches!(reason, AgentError::Exited { .. }), "{reason:?}");
}

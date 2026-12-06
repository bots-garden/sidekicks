// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! `Permissions`: requests answered once, Stop, the refusal count, and a real connection to the
//! fake agent of `sidekicks-testkit`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use futures::executor::block_on;
use sidekicks_acp::{
    AgentCommand, ClientHandler, Connection, PendingAnswer, PermissionAnswer, PermissionKind,
    PermissionOption, PermissionRequest, SessionId, StopReason, ToolCall, ToolKind, Update,
};
use sidekicks_channels::{
    ChannelEvent, Message, Outcome, PROPOSE_STOP_AFTER, Permission, PermissionError,
    PermissionResolved, Permissions, Role,
};
use sidekicks_events::Recorder;
use sidekicks_testkit::{fake_agent, prompts};

fn option(id: &str, kind: PermissionKind) -> PermissionOption {
    PermissionOption {
        id: id.into(),
        name: id.into(),
        kind,
    }
}

/// A request for `t1` with mm's four options, in mm's order.
fn request(tool_call: &str) -> PermissionRequest {
    PermissionRequest {
        options: vec![
            option("allow", PermissionKind::AllowOnce),
            option("allow_always", PermissionKind::AllowAlways),
            option("reject", PermissionKind::RejectOnce),
            option("never", PermissionKind::RejectAlways),
        ],
        ..PermissionRequest::new(SessionId("s1".into()), tool_call)
    }
}

fn setup() -> (Permissions, Arc<Recorder<ChannelEvent>>) {
    let events = Arc::new(Recorder::new());
    (Permissions::new(events.clone()), events)
}

fn requested(events: &Recorder<ChannelEvent>) -> Vec<Permission> {
    events
        .all()
        .into_iter()
        .filter_map(|event| match event {
            ChannelEvent::PermissionRequested(permission) => Some(permission),
            _ => None,
        })
        .collect()
}

fn resolved(events: &Recorder<ChannelEvent>) -> Vec<PermissionResolved> {
    events
        .all()
        .into_iter()
        .filter_map(|event| match event {
            ChannelEvent::PermissionResolved(resolved) => Some(resolved),
            _ => None,
        })
        .collect()
}

#[test]
fn a_request_carries_what_the_call_does_and_never_comes_before_reject() {
    let (permissions, events) = setup();
    let full = PermissionRequest {
        title: "bash: rm notes.txt".into(),
        kind: Some(ToolKind::Execute),
        raw_input: Some(r#"{"command":"rm notes.txt"}"#.into()),
        locations: vec![PathBuf::from("/workspace/notes.txt")],
        ..request("t1")
    };
    let _answer = permissions.request("general", "alice", None, full);
    let permission = &requested(&events)[0];
    assert_eq!(permission.id, "p-1");
    assert_eq!(permission.request.title, "bash: rm notes.txt");
    assert_eq!(permission.request.kind, Some(ToolKind::Execute));
    assert_eq!(
        permission.request.raw_input.as_deref(),
        Some(r#"{"command":"rm notes.txt"}"#)
    );
    assert_eq!(
        permission.request.locations,
        [PathBuf::from("/workspace/notes.txt")]
    );
    let shown: Vec<_> = permission
        .request
        .options
        .iter()
        .map(|option| option.id.as_str())
        .collect();
    assert_eq!(shown, ["allow", "allow_always", "never", "reject"]);
    assert_eq!(permission.reject_option().unwrap().id, "never");
}

#[test]
fn reject_falls_back_on_reject_once_when_never_is_not_offered() {
    let (permissions, events) = setup();
    let request = PermissionRequest {
        options: vec![
            option("reject", PermissionKind::RejectOnce),
            option("allow", PermissionKind::AllowOnce),
        ],
        ..request("t1")
    };
    let _answer = permissions.request("general", "alice", None, request);
    assert_eq!(requested(&events)[0].reject_option().unwrap().id, "reject");
}

#[test]
fn a_request_naming_its_call_only_is_completed_from_the_answer() {
    let (permissions, events) = setup();
    let mut answer = Message::new("m7", "general", Role::Agent, "alice");
    answer.apply(&Update::ToolCall(ToolCall {
        kind: ToolKind::Edit,
        input: Some("notes.txt".into()),
        ..ToolCall::new("t1", "write_file: notes.txt")
    }));
    let _answer = permissions.request("general", "alice", Some(&answer), request("t1"));
    let permission = &requested(&events)[0];
    assert_eq!(permission.message.as_deref(), Some("m7"));
    assert_eq!(permission.request.title, "write_file: notes.txt");
    assert_eq!(permission.request.kind, Some(ToolKind::Edit));
    assert_eq!(permission.request.input.as_deref(), Some("notes.txt"));
}

#[test]
fn a_request_is_answered_once() {
    let (permissions, events) = setup();
    let answer = permissions.request("general", "alice", None, request("t1"));
    assert_eq!(
        permissions.answer("p-1", "maybe"),
        Err(PermissionError::UnknownOption {
            id: "p-1".into(),
            option: "maybe".into()
        })
    );
    permissions.answer("p-1", "allow").unwrap();
    assert_eq!(
        permissions.answer("p-1", "never"),
        Err(PermissionError::NotPending { id: "p-1".into() })
    );
    assert_eq!(block_on(answer), PermissionAnswer::Selected("allow".into()));
    assert_eq!(resolved(&events).len(), 1);
    assert_eq!(
        resolved(&events)[0].outcome,
        Outcome::Selected {
            option: "allow".into(),
            kind: PermissionKind::AllowOnce
        }
    );
    assert_eq!(permissions.pending("general"), []);
}

#[test]
fn stop_cancels_the_pending_requests_of_its_channel_only() {
    let (permissions, events) = setup();
    let first = permissions.request("general", "alice", None, request("t1"));
    let second = permissions.request("general", "bob", None, request("t2"));
    let elsewhere = permissions.request("random", "alice", None, request("t3"));
    permissions.cancel("general", Some("bob"));
    assert_eq!(permissions.pending("general").len(), 1);
    permissions.cancel("general", None);
    assert_eq!(permissions.pending("general"), []);
    assert_eq!(block_on(first), PermissionAnswer::Cancelled);
    assert_eq!(block_on(second), PermissionAnswer::Cancelled);
    assert_eq!(
        permissions.answer("p-1", "allow"),
        Err(PermissionError::NotPending { id: "p-1".into() })
    );
    assert_eq!(permissions.pending("random").len(), 1);
    let outcomes: Vec<_> = resolved(&events).into_iter().map(|r| r.outcome).collect();
    assert_eq!(outcomes, [Outcome::Cancelled, Outcome::Cancelled]);
    drop(elsewhere);
}

#[test]
fn a_request_the_connection_gave_up_on_is_resolved_cancelled() {
    let (permissions, events) = setup();
    drop(permissions.request("general", "alice", None, request("t1")));
    assert_eq!(permissions.pending("general"), []);
    assert_eq!(resolved(&events)[0].outcome, Outcome::Cancelled);
}

#[test]
fn after_repeated_refusals_in_a_turn_the_interface_is_told_to_propose_stopping() {
    let (permissions, events) = setup();
    permissions.begin_turn("general", "alice");
    for (index, choice) in ["reject", "allow", "never"].into_iter().enumerate() {
        let _answer = permissions.request("general", "alice", None, request("t1"));
        permissions
            .answer(&format!("p-{}", index + 1), choice)
            .unwrap();
    }
    assert_eq!(
        permissions.rejections("general", "alice"),
        PROPOSE_STOP_AFTER
    );
    // Another agent's count is its own.
    let _other = permissions.request("general", "bob", None, request("t9"));
    let _again = permissions.request("general", "alice", None, request("t1"));
    let shown = requested(&events);
    let flags: Vec<_> = shown.iter().map(Permission::propose_stop).collect();
    assert_eq!(flags, [false, false, false, false, true]);
    assert_eq!(resolved(&events)[2].rejections, 2);
    // A new turn starts from zero.
    permissions.begin_turn("general", "alice");
    let _fresh = permissions.request("general", "alice", None, request("t1"));
    assert!(!requested(&events).last().unwrap().propose_stop());
}

/// The session handler of a channel `general` with one agent, `alice`.
struct Channel(Permissions);

impl ClientHandler for Channel {
    fn update(&self, _session: &SessionId, _update: Update) {}

    fn request_permission(&self, request: PermissionRequest) -> PendingAnswer {
        self.0.request("general", "alice", None, request)
    }
}

async fn open(permissions: &Permissions) -> (Arc<Connection>, SessionId) {
    let command = AgentCommand::new(fake_agent().display().to_string());
    let connection = Connection::open(&command, Arc::new(Channel(permissions.clone())), |task| {
        tokio::spawn(task);
    })
    .await
    .expect("the fake agent starts");
    let session = connection
        .new_session(&std::env::temp_dir())
        .await
        .expect("a session");
    (Arc::new(connection), session)
}

/// Waits until a request of `general` waits, and returns its id.
async fn first_pending(permissions: &Permissions) -> String {
    loop {
        if let Some(permission) = permissions.pending("general").first() {
            return permission.id.clone();
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn the_person_s_choice_reaches_the_agent() {
    let (permissions, events) = setup();
    let (connection, session) = open(&permissions).await;
    let answer = async {
        let id = first_pending(&permissions).await;
        let never = requested(&events)[0].reject_option().unwrap().id.clone();
        permissions.answer(&id, &never).unwrap();
    };
    let (stop, ()) = tokio::join!(connection.prompt(&session, "hello"), answer);
    assert_eq!(stop, Ok(StopReason::EndTurn));
    assert_eq!(permissions.rejections("general", "alice"), 1);
    Arc::into_inner(connection).unwrap().close().await.unwrap();
}

#[tokio::test]
async fn stop_while_a_card_is_open_ends_the_turn_cancelled() {
    let (permissions, events) = setup();
    let (connection, session) = open(&permissions).await;
    let stop = async {
        first_pending(&permissions).await;
        // Stop: the cards close, and `session/cancel` reaches the agent.
        permissions.cancel("general", None);
        connection.cancel(&session).unwrap();
    };
    let (ended, ()) = tokio::join!(
        tokio::time::timeout(
            Duration::from_secs(5),
            connection.prompt(&session, prompts::PERMISSION_STRICT)
        ),
        stop
    );
    assert_eq!(ended, Ok(Ok(StopReason::Cancelled)));
    assert_eq!(resolved(&events)[0].outcome, Outcome::Cancelled);
    Arc::into_inner(connection).unwrap().close().await.unwrap();
}

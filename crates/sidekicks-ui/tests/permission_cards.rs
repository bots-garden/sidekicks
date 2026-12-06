// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The permission cards of the conversation, driven through the scripted service of
//! `sidekicks-app`: the request in plain words with the four answers, the plain refusal that is
//! "never in this session" when offered, answering by mouse or keyboard (one answer, then the
//! outcome in words and no button), Stop, offered strongly once the agent insists.

mod support;

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use sidekicks_app::conversation::{
    ChannelEvent, Conversations, PendingAnswer, PermissionAnswer, PermissionKind, PermissionOption,
    PermissionRequest, ScriptedConversations, SessionId, ToolKind, Turn,
};
use sidekicks_app::events::channel;
use sidekicks_ui::conversation::ConversationViewProps;
use sidekicks_ui::theme::SidekicksThemeProps;
use support::{Harness, Node};
use zgui::prelude::*;
use zgui::view;
use zgui::view::AttrName;
use zgui::vocab::Role;

/// The view, with a turn of alice open, and the service behind it.
fn answering() -> (Harness, Turn, ScriptedConversations) {
    let turns: Arc<Mutex<Vec<Turn>>> = Arc::default();
    let services: Arc<Mutex<Vec<ScriptedConversations>>> = Arc::default();
    let (started, kept) = (turns.clone(), services.clone());
    let harness = Harness::mount(move || {
        let (emitter, receiver) = channel::<ChannelEvent>();
        let service = ScriptedConversations::new("alice", Arc::new(emitter), move |turn| {
            started.lock().unwrap().push(turn);
        });
        service.send("general", "Clean the build");
        kept.lock().unwrap().push(service.clone());
        view! {
            SidekicksTheme {
                ConversationView(
                    channel = "general".to_owned(),
                    agent = "alice".to_owned(),
                    service = Rc::new(service),
                    events = receiver,
                )
            }
        }
    });
    let turn = turns.lock().unwrap().remove(0);
    let service = services.lock().unwrap().remove(0);
    (harness, turn, service)
}

fn option(id: &str, kind: PermissionKind) -> PermissionOption {
    PermissionOption {
        id: id.into(),
        name: format!("agent says {id}"),
        kind,
    }
}

/// A command `command`, offering `options`.
fn request(command: &str, options: Vec<PermissionOption>) -> PermissionRequest {
    PermissionRequest {
        title: format!("bash: {command}"),
        kind: Some(ToolKind::Execute),
        raw_input: Some(format!(r#"{{"command":"{command}"}}"#)),
        input: Some(command.into()),
        options,
        ..PermissionRequest::new(SessionId("s1".into()), "t1")
    }
}

/// mm's four options, in mm's order.
fn four() -> Vec<PermissionOption> {
    vec![
        option("allow", PermissionKind::AllowOnce),
        option("allow_always", PermissionKind::AllowAlways),
        option("reject", PermissionKind::RejectOnce),
        option("never", PermissionKind::RejectAlways),
    ]
}

fn ask(harness: &Harness, turn: &Turn, request: PermissionRequest) -> PendingAnswer {
    let answer = turn.ask(request);
    harness.frame();
    answer
}

/// The answer given so far, without waiting.
fn given(answer: &mut PendingAnswer) -> Option<PermissionAnswer> {
    match answer
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(answer) => Some(answer),
        Poll::Pending => None,
    }
}

/// The elements carrying `class`.
fn with_class(harness: &Harness, class: &str) -> Vec<Node> {
    let tree = harness.window.dom.tree();
    harness
        .nodes()
        .into_iter()
        .filter(|&node| tree.classes(node).iter().any(|each| each.as_ref() == class))
        .collect()
}

fn attribute(harness: &Harness, node: Node, name: &'static str) -> Option<String> {
    harness
        .window
        .dom
        .tree()
        .attribute(node, AttrName::new(name))
}

/// The answer buttons of the cards: (name, `data-kind`, `data-variant`), in order.
fn answer_buttons(harness: &Harness) -> Vec<(String, String, String)> {
    let tree = harness.window.dom.tree();
    harness
        .by_role(Role::Button)
        .into_iter()
        .filter_map(|node| {
            let kind = attribute(harness, node, "data-kind")?;
            let name = tree.semantics(node)?.label?.as_ref().to_owned();
            let variant = attribute(harness, node, "data-variant").unwrap_or_default();
            Some((name, kind, variant))
        })
        .collect()
}

/// The one card: its node, its accessible name, its `data-state`.
fn the_card(harness: &Harness) -> (Node, String, String) {
    let cards = with_class(harness, "sk-permission");
    assert_eq!(cards.len(), 1, "one card");
    let card = cards[0];
    let semantics = harness.window.dom.tree().semantics(card).expect("named");
    let name = semantics.label.map(|label| label.as_ref().to_owned());
    (
        card,
        name.unwrap_or_default(),
        attribute(harness, card, "data-state").unwrap_or_default(),
    )
}

#[test]
fn a_card_says_what_the_agent_wants_and_offers_the_four_answers() {
    let (harness, turn, _service) = answering();
    let _answer = ask(&harness, &turn, request("cargo clean", four()));

    let (card, name, state) = the_card(&harness);
    assert_eq!(name, "Permission request: alice wants to run a command");
    assert_eq!(state, "waiting");
    let role = harness.window.dom.tree().semantics(card).map(|s| s.role);
    assert_eq!(role, Some(Role::Alert), "announced while it waits");
    let text = harness.text();
    assert!(text.contains("alice wants to run a command"), "{text}");
    assert!(text.contains("cargo clean"), "{text}");
    assert!(text.contains("Technical details"), "{text}");
    assert!(!text.contains("may not be undoable"), "{text}");

    let buttons = answer_buttons(&harness);
    let named: Vec<(&str, &str)> = buttons
        .iter()
        .map(|(name, kind, _)| (name.as_str(), kind.as_str()))
        .collect();
    assert_eq!(
        named,
        [
            ("Allow once", "allow_once"),
            ("Always allow in this session", "allow_always"),
            ("Refuse for this session", "reject_always"),
            ("Refuse just this once", "reject_once"),
        ],
        "allow first, then never before reject once"
    );
    let variants: Vec<&str> = buttons
        .iter()
        .map(|(_, _, variant)| variant.as_str())
        .collect();
    assert_eq!(variants, ["default", "secondary", "outline", "ghost"]);
    assert!(harness.by_label("Stop the answer of alice").is_some());
}

#[test]
fn the_card_goes_under_the_answer_that_asks() {
    let (harness, turn, _service) = answering();
    let _answer = ask(&harness, &turn, request("ls", four()));
    let answer_row = with_class(&harness, "sk-message")
        .into_iter()
        .find(|&node| attribute(&harness, node, "data-role").as_deref() == Some("agent"))
        .expect("the answer");
    let shown = harness.window.dom.tree().text_content(answer_row);
    assert!(shown.contains("alice wants to run a command"), "{shown}");
}

#[test]
fn the_plain_refusal_is_reject_once_when_never_is_not_offered() {
    let (harness, turn, _service) = answering();
    let mut answer = ask(
        &harness,
        &turn,
        request(
            "ls",
            vec![
                option("reject", PermissionKind::RejectOnce),
                option("allow", PermissionKind::AllowOnce),
            ],
        ),
    );
    let buttons = answer_buttons(&harness);
    assert_eq!(
        buttons
            .iter()
            .map(|(name, _, variant)| (name.as_str(), variant.as_str()))
            .collect::<Vec<_>>(),
        [
            ("Allow once", "default"),
            ("Refuse just this once", "outline")
        ]
    );
    assert!(harness.click_label("Refuse just this once"));
    assert_eq!(
        given(&mut answer),
        Some(PermissionAnswer::Selected("reject".into()))
    );
    assert!(harness.text().contains("Refused this time."));
}

#[test]
fn answering_shows_the_outcome_and_removes_the_buttons() {
    let (harness, turn, service) = answering();
    let mut answer = ask(&harness, &turn, request("cargo clean", four()));
    assert_eq!(given(&mut answer), None);

    assert!(harness.click_label("Refuse for this session"));
    assert_eq!(
        given(&mut answer),
        Some(PermissionAnswer::Selected("never".into())),
        "the plain refusal is never in this session"
    );
    let (card, _, state) = the_card(&harness);
    assert_eq!(state, "refused");
    let role = harness.window.dom.tree().semantics(card).map(|s| s.role);
    assert_eq!(role, Some(Role::Group));
    let text = harness.text();
    assert!(text.contains("Refused for this session."), "{text}");
    assert!(
        answer_buttons(&harness).is_empty(),
        "no button once answered"
    );
    assert!(harness.by_label("Stop the answer of alice").is_none());
    assert!(service.permissions("general").is_empty(), "nothing waits");
}

#[test]
fn each_answer_has_its_outcome_in_words() {
    for (button, said) in [
        ("Allow once", "Allowed once."),
        ("Always allow in this session", "Allowed for this session."),
        ("Refuse just this once", "Refused this time."),
    ] {
        let (harness, turn, _service) = answering();
        let _answer = ask(&harness, &turn, request("ls", four()));
        assert!(harness.click_label(button));
        let text = harness.text();
        assert!(text.contains(said), "{button}: {text}");
        assert_eq!(
            the_card(&harness).2,
            if button.starts_with("Refuse") {
                "refused"
            } else {
                "allowed"
            }
        );
    }
}

#[test]
fn an_answer_can_be_given_with_the_keyboard() {
    let (harness, turn, _service) = answering();
    let mut answer = ask(&harness, &turn, request("ls", four()));
    let allow = harness.by_label("Allow once").expect("the allow button");
    harness.press(allow, NamedKey::Enter);
    assert_eq!(
        given(&mut answer),
        Some(PermissionAnswer::Selected("allow".into()))
    );
    assert!(harness.text().contains("Allowed once."));
}

#[test]
fn stop_cancels_the_request_and_the_card_says_so() {
    let (harness, turn, _service) = answering();
    let mut answer = ask(&harness, &turn, request("ls", four()));
    let stop = harness
        .by_label("Stop the answer of alice")
        .expect("Stop on the card");
    assert_eq!(
        attribute(&harness, stop, "data-variant").as_deref(),
        Some("ghost")
    );
    assert!(harness.click(stop));
    assert_eq!(given(&mut answer), Some(PermissionAnswer::Cancelled));
    let text = harness.text();
    assert!(
        text.contains("Not answered: the answer was stopped."),
        "{text}"
    );
    assert_eq!(the_card(&harness).2, "cancelled");
    assert!(
        answer_buttons(&harness).is_empty(),
        "no button once cancelled"
    );
}

#[test]
fn stop_is_proposed_strongly_once_the_agent_insists() {
    let (harness, turn, _service) = answering();
    for _ in 0..2 {
        let _refused = ask(&harness, &turn, request("rm -rf build", four()));
        assert!(harness.click_label("Refuse just this once"));
    }
    let _third = ask(&harness, &turn, request("rm -rf build", four()));
    let text = harness.text();
    assert!(
        text.contains("alice insists after 2 refusals. You can stop it."),
        "{text}"
    );
    assert!(text.contains("may not be undoable"), "rm warns: {text}");
    let stop = harness
        .by_label("Stop the answer of alice")
        .expect("Stop on the waiting card");
    assert_eq!(
        attribute(&harness, stop, "data-variant").as_deref(),
        Some("destructive")
    );
}

#[test]
fn a_view_opened_while_a_request_waits_shows_its_card() {
    let (emitter, receiver) = channel::<ChannelEvent>();
    let turns: Arc<Mutex<Vec<Turn>>> = Arc::default();
    let started = turns.clone();
    let service = ScriptedConversations::new("alice", Arc::new(emitter), move |turn| {
        started.lock().unwrap().push(turn);
    });
    service.send("general", "Hello");
    let turn = turns.lock().unwrap().remove(0);
    let _answer = turn.ask(request("ls", four()));
    // The events emitted before the view existed are not replayed: the card comes from the
    // service's list of the requests waiting.
    let _ = receiver.try_batch();
    let harness = Harness::mount(move || {
        view! {
            ConversationView(
                channel = "general".to_owned(),
                agent = "alice".to_owned(),
                service = Rc::new(service),
                events = receiver,
            )
        }
    });
    assert_eq!(the_card(&harness).2, "waiting");
    assert_eq!(answer_buttons(&harness).len(), 4);
}

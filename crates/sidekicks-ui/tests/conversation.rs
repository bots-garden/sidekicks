// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The conversation view driven like a person would, against the scripted service of
//! `sidekicks-app` (no agent): sending, the answer streaming in, the queue, Stop, the stuck-agent
//! banner, ↑ in the message box, following the stream, and one update per frame at 500 chunks.

mod support;

use std::rc::Rc;
use std::sync::{Arc, Mutex};

use sidekicks_app::conversation::{
    ChannelEvent, ScriptedConversations, StopReason, ToolCall, ToolCallUpdate, ToolStatus, Turn,
    Update,
};
use sidekicks_app::events::channel;
use sidekicks_ui::conversation::ConversationViewProps;
use sidekicks_ui::theme::SidekicksThemeProps;
use support::{Harness, Node};
use zgui::prelude::*;
use zgui::view;
use zgui::view::{ObservedValue, ScrollPosition};
use zgui::vocab::{Modifiers, Role};
use zgui_testkit_view::Op;

/// The turns the scripted agent was asked to answer, oldest first.
type Turns = Arc<Mutex<Vec<Turn>>>;

fn mounted() -> (Harness, Turns) {
    let turns: Turns = Arc::default();
    let started = turns.clone();
    let harness = Harness::mount(move || {
        let (emitter, receiver) = channel::<ChannelEvent>();
        let service = ScriptedConversations::new("alice", Arc::new(emitter), move |turn| {
            started.lock().unwrap().push(turn);
        });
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
    (harness, turns)
}

fn field(harness: &Harness) -> Node {
    harness.by_label("Your message").expect("the message box")
}

/// Types `text` in the message box, key by key, as a keyboard does.
fn type_in(harness: &Harness, text: &str) {
    let field = field(harness);
    for character in text.chars() {
        harness
            .window
            .dispatcher()
            .key(field, Key::Character(character.to_string().into()));
    }
    harness.frame();
}

fn send(harness: &Harness, text: &str) {
    type_in(harness, text);
    harness.press(field(harness), NamedKey::Enter);
}

/// The turn started last.
fn turn(turns: &Turns) -> Turn {
    turns.lock().unwrap().remove(0)
}

fn failed_tool(turn: &Turn, id: &str) {
    assert!(turn.update(&Update::ToolCall(ToolCall::new(id, "bash: make"))));
    assert!(turn.update(&Update::ToolCallUpdate(ToolCallUpdate {
        status: Some(ToolStatus::Failed),
        ..ToolCallUpdate::new(id)
    })));
}

#[test]
fn enter_sends_and_the_answer_streams_in() {
    let (harness, turns) = mounted();
    assert!(
        harness
            .text()
            .contains("Write your first message to alice.")
    );
    send(&harness, "Hello");
    let answer = turn(&turns);
    assert_eq!(answer.prompt(), "Hello");
    let text = harness.text();
    assert!(text.contains("YouHello"), "{text}");
    assert!(text.contains("alice is answering…"), "{text}");
    assert!(text.contains("thinking…"), "{text}");

    assert!(answer.update(&Update::Message("Hi ".into())));
    assert!(answer.update(&Update::Message("there".into())));
    let text = harness.text();
    assert!(text.contains("Hi there"), "{text}");
    assert!(text.contains("writing…"), "{text}");

    answer.finish(StopReason::EndTurn);
    let text = harness.text();
    assert!(!text.contains("answering"), "{text}");
    assert!(!text.contains("writing…"), "{text}");
}

#[test]
fn shift_enter_starts_a_new_line_and_sends_nothing() {
    let (harness, turns) = mounted();
    type_in(&harness, "one");
    harness
        .window
        .dispatcher()
        .with_modifiers(Modifiers::SHIFT)
        .key(field(&harness), Key::Named(NamedKey::Enter));
    harness.frame();
    type_in(&harness, "two");
    assert_eq!(turns.lock().unwrap().len(), 0, "Shift+Enter sends nothing");
    harness.press(field(&harness), NamedKey::Enter);
    assert_eq!(turn(&turns).prompt(), "one\ntwo");
}

#[test]
fn the_message_box_is_emptied_once_sent() {
    let (harness, _turns) = mounted();
    send(&harness, "Hello");
    let shown = harness.window.dom.tree().text_content(field(&harness));
    assert_eq!(shown, "", "an empty box is back at its first height");
}

#[test]
fn the_send_button_sends_too() {
    let (harness, turns) = mounted();
    type_in(&harness, "Hi");
    assert!(harness.click_label("Send"));
    assert_eq!(turn(&turns).prompt(), "Hi");
}

#[test]
fn a_message_sent_during_an_answer_waits_and_stop_drops_it() {
    let (harness, turns) = mounted();
    send(&harness, "first");
    send(&harness, "second");
    let text = harness.text();
    assert!(
        text.contains("secondwaiting") || text.contains("waiting"),
        "{text}"
    );
    assert!(text.contains("alice is answering… · 1 waiting"), "{text}");
    assert_eq!(turns.lock().unwrap().len(), 1, "one turn at a time");

    let stop = harness
        .nodes()
        .into_iter()
        .find(|&node| harness.window.dom.tree().text_content(node) == "■ Stop")
        .expect("a Stop button while the answer is written");
    assert!(harness.click(stop));
    let text = harness.text();
    assert!(text.contains("Answer stopped."), "{text}");
    assert!(
        text.contains("Message not sent (answer stopped)."),
        "{text}"
    );
    assert!(!text.contains("■ Stop"), "{text}");
}

#[test]
fn a_waiting_message_is_answered_when_the_turn_ends() {
    let (harness, turns) = mounted();
    send(&harness, "first");
    send(&harness, "second");
    turn(&turns).finish(StopReason::EndTurn);
    harness.frame();
    assert_eq!(turn(&turns).prompt(), "second");
    assert!(harness.text().contains("alice is answering…"));
    assert!(!harness.text().contains("1 waiting"));
}

#[test]
fn the_stuck_banner_offers_to_stop_after_three_failed_tools() {
    let (harness, turns) = mounted();
    send(&harness, "build it");
    let answer = turn(&turns);
    failed_tool(&answer, "t1");
    failed_tool(&answer, "t2");
    harness.frame();
    assert_eq!(
        harness.by_role(Role::Alert),
        [],
        "two failures are not a loop"
    );

    failed_tool(&answer, "t3");
    harness.frame();
    assert_eq!(harness.by_role(Role::Alert).len(), 1);
    let text = harness.text();
    assert!(
        text.contains("alice is going in circles: 3 tools failed in a row."),
        "{text}"
    );
    let stop = harness
        .nodes()
        .into_iter()
        .find(|&node| harness.window.dom.tree().text_content(node) == "■ Stop alice")
        .expect("the banner's button");
    harness.click(stop);
    assert_eq!(harness.by_role(Role::Alert), []);
    assert!(harness.text().contains("Answer stopped."));
    assert!(!answer.update(&Update::Message("late".into())));
}

#[test]
fn arrow_up_brings_back_the_last_message() {
    let (harness, turns) = mounted();
    send(&harness, "first");
    turn(&turns).finish(StopReason::EndTurn);
    send(&harness, "second");
    harness.press(field(&harness), NamedKey::ArrowUp);
    let shown = |harness: &Harness| harness.window.dom.tree().text_content(field(harness));
    assert_eq!(shown(&harness), "second");
    harness.press(field(&harness), NamedKey::ArrowUp);
    assert_eq!(shown(&harness), "first");
    harness.press(field(&harness), NamedKey::ArrowDown);
    assert_eq!(shown(&harness), "second");
}

/// The element that scrolls the messages.
fn viewport(harness: &Harness) -> Node {
    let tree = harness.window.dom.tree();
    harness
        .nodes()
        .into_iter()
        .find(|&node| {
            tree.classes(node)
                .iter()
                .any(|class| class.as_ref() == "zui-scroll-area__viewport")
        })
        .expect("the message list scrolls")
}

/// Says where the reader is: `offset` down a list `content` high in a port 600 high.
fn scrolled(harness: &Harness, offset: f32, content: f32) {
    use zgui::geom::{DevicePx, Point, Size};
    let position = ScrollPosition {
        offset: Point::new(DevicePx(0.0), DevicePx(offset)),
        content_size: Size::new(DevicePx(800.0), DevicePx(content)),
        scrollport: Size::new(DevicePx(800.0), DevicePx(600.0)),
    };
    harness
        .window
        .dom
        .deliver(viewport(harness), ObservedValue::ScrollPosition(position));
    harness.frame();
}

fn scrolls(harness: &Harness) -> usize {
    let count = harness
        .window
        .transcript
        .ops()
        .iter()
        .filter(|op| matches!(op, Op::Scroll { .. }))
        .count();
    harness.window.transcript.clear();
    count
}

#[test]
fn the_list_follows_the_stream_until_the_reader_scrolls_up() {
    let (harness, turns) = mounted();
    send(&harness, "Hello");
    let answer = turn(&turns);
    scrolled(&harness, 900.0, 1500.0);
    scrolls(&harness);

    assert!(answer.update(&Update::Message("more".into())));
    harness.frame();
    assert_eq!(
        scrolls(&harness),
        1,
        "at the bottom, new words are followed"
    );

    scrolled(&harness, 200.0, 1600.0);
    scrolls(&harness);
    assert!(answer.update(&Update::Message(" and more".into())));
    harness.frame();
    assert_eq!(
        scrolls(&harness),
        0,
        "scrolled up, the reader is left alone"
    );

    scrolled(&harness, 1000.0, 1600.0);
    assert!(answer.update(&Update::Message(" again".into())));
    harness.frame();
    assert!(
        scrolls(&harness) >= 1,
        "back at the bottom, it follows again"
    );
}

#[test]
fn a_stream_of_500_chunks_between_two_frames_is_one_update() {
    let (harness, turns) = mounted();
    send(&harness, "Hello");
    let answer = turn(&turns);
    assert!(answer.update(&Update::Message("start".into())));
    harness.frame();
    harness.window.transcript.clear();

    for _ in 0..500 {
        assert!(answer.update(&Update::Message("x".into())));
    }
    harness.frame();
    let texts: Vec<String> = harness
        .window
        .transcript
        .ops()
        .into_iter()
        .filter_map(|op| match op {
            Op::SetText { text, .. } => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(texts.len(), 1, "{texts:?}");
    assert_eq!(texts[0], format!("start{}", "x".repeat(500)));
}

#[test]
fn the_conversation_follows_the_language() {
    use sidekicks_ui::i18n::{Language, provide_language};
    let language = RwSignal::new(Language::French);
    let harness = Harness::mount(move || {
        provide_language(language);
        let (emitter, receiver) = channel::<ChannelEvent>();
        let service = ScriptedConversations::new("alice", Arc::new(emitter), |_turn| {});
        view! {
            ConversationView(
                channel = "general".to_owned(),
                agent = "alice".to_owned(),
                service = Rc::new(service),
                events = receiver,
            )
        }
    });
    assert!(
        harness
            .text()
            .contains("Écrivez votre premier message à alice.")
    );
    assert!(harness.by_label("Votre message").is_some());
    language.set(Language::English);
    assert!(
        harness
            .text()
            .contains("Write your first message to alice.")
    );
}

#[test]
fn an_answer_that_fails_says_why_in_plain_words() {
    let (harness, turns) = mounted();
    send(&harness, "Hello");
    turn(&turns)
        .fail("The agent stopped: Process exited with exit status: 1: sandbox \"alice\" not found");
    let text = harness.text();
    assert!(text.contains("The answer ended with an error."), "{text}");
    assert!(
        text.contains("The sbx sandbox alice does not exist."),
        "{text}"
    );
    assert!(text.contains("sbx env create"), "what to do: {text}");
    assert_eq!(
        harness.expanded("Technical details"),
        Some(false),
        "the raw text is folded"
    );
    let named = harness.by_label("Error: The sbx sandbox alice does not exist.");
    let role = named.and_then(|node| harness.window.dom.tree().semantics(node).map(|s| s.role));
    assert_eq!(
        role,
        Some(Role::Group),
        "kept in the history, not announced"
    );
    assert!(harness.click_label("Technical details"));
    assert_eq!(harness.expanded("Technical details"), Some(true));
    assert!(harness.text().contains("exit status: 1"));
}

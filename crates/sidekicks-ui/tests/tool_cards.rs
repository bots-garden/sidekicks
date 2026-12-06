// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The tool call cards of the conversation, driven through the scripted service of
//! `sidekicks-app`: a card per call updated in place through its statuses, the lines of a diff,
//! a long output folded then unfolded with the mouse and the keyboard, a failed call.

mod support;

use std::rc::Rc;
use std::sync::{Arc, Mutex};

use sidekicks_app::conversation::{
    ChannelEvent, Conversations, Diff, ScriptedConversations, ToolCall, ToolCallUpdate, ToolKind,
    ToolStatus, Turn, Update,
};
use sidekicks_app::events::channel;
use sidekicks_ui::conversation::ConversationViewProps;
use sidekicks_ui::theme::SidekicksThemeProps;
use support::{Harness, Node};
use zgui::prelude::*;
use zgui::view;
use zgui::view::AttrName;
use zgui::vocab::Role;

/// The view, with a turn of alice open.
fn answering() -> (Harness, Turn) {
    let turns: Arc<Mutex<Vec<Turn>>> = Arc::default();
    let started = turns.clone();
    let harness = Harness::mount(move || {
        let (emitter, receiver) = channel::<ChannelEvent>();
        let service = ScriptedConversations::new("alice", Arc::new(emitter), move |turn| {
            started.lock().unwrap().push(turn);
        });
        service.send("general", "Fix the notes");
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
    (harness, turn)
}

fn update(harness: &Harness, turn: &Turn, update: &Update) {
    assert!(turn.update(update));
    harness.frame();
}

fn status(turn_id: &str, status: ToolStatus) -> Update {
    Update::ToolCallUpdate(ToolCallUpdate {
        status: Some(status),
        ..ToolCallUpdate::new(turn_id)
    })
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

/// The headers of the cards: buttons whose name starts with a kind of tool.
fn card_headers(harness: &Harness) -> Vec<(Node, String, Option<bool>)> {
    let tree = harness.window.dom.tree();
    harness
        .by_role(Role::Button)
        .into_iter()
        .filter_map(|node| {
            let semantics = tree.semantics(node)?;
            let label = semantics.label?.as_ref().to_owned();
            (label.starts_with("Command:") || label.starts_with("Edit:")).then_some((
                node,
                label,
                semantics.expanded,
            ))
        })
        .collect()
}

fn the_card(harness: &Harness) -> (Node, String, Option<bool>) {
    let headers = card_headers(harness);
    assert_eq!(headers.len(), 1, "one card: {headers:?}");
    headers.into_iter().next().unwrap()
}

#[test]
fn a_card_is_created_then_updated_in_place_through_its_statuses() {
    let (harness, turn) = answering();
    update(
        &harness,
        &turn,
        &Update::ToolCall(ToolCall {
            kind: ToolKind::Execute,
            input: Some("ls -la".into()),
            ..ToolCall::new("t1", "List the files")
        }),
    );
    let (_, label, expanded) = the_card(&harness);
    assert_eq!(label, "Command: List the files — waiting");
    assert_eq!(expanded, Some(true), "a short call shows its details");
    let text = harness.text();
    assert!(text.contains("Input") && text.contains("ls -la"), "{text}");

    update(&harness, &turn, &status("t1", ToolStatus::InProgress));
    assert_eq!(the_card(&harness).1, "Command: List the files — running");

    update(
        &harness,
        &turn,
        &Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::Completed),
            output: Some("README.md\nsrc".into()),
            ..ToolCallUpdate::new("t1")
        }),
    );
    assert_eq!(the_card(&harness).1, "Command: List the files — done");
    assert_eq!(with_class(&harness, "sk-tool").len(), 1, "no new row");
    let text = harness.text();
    assert!(
        text.contains("Output") && text.contains("README.md\nsrc"),
        "{text}"
    );
    let card = with_class(&harness, "sk-tool")[0];
    let state = harness
        .window
        .dom
        .tree()
        .attribute(card, AttrName::new("data-status"));
    assert_eq!(state.as_deref(), Some("completed"));
}

#[test]
fn an_edit_shows_its_removed_and_added_lines() {
    let (harness, turn) = answering();
    update(
        &harness,
        &turn,
        &Update::ToolCall(ToolCall {
            kind: ToolKind::Edit,
            diffs: vec![Diff::new(
                "notes.md",
                Some("keep\nold line"),
                "keep\nnew line",
            )],
            ..ToolCall::new("t1", "notes.md")
        }),
    );
    let text = harness.text();
    assert!(text.contains("Change — notes.md"), "{text}");
    let tree = harness.window.dom.tree();
    let lines: Vec<(Option<String>, String)> = with_class(&harness, "sk-tool-line")
        .into_iter()
        .map(|node| {
            (
                tree.attribute(node, AttrName::new("data-change")),
                tree.text_content(node),
            )
        })
        .collect();
    assert_eq!(
        lines,
        [
            (Some("same".into()), "  keep".into()),
            (Some("removed".into()), "- old line".into()),
            (Some("added".into()), "+ new line".into()),
        ]
    );
}

#[test]
fn a_long_output_is_folded_then_unfolded_by_mouse_and_keyboard() {
    let (harness, turn) = answering();
    let output: Vec<String> = (1..=30).map(|n| format!("line {n}")).collect();
    update(
        &harness,
        &turn,
        &Update::ToolCall(ToolCall {
            kind: ToolKind::Execute,
            status: ToolStatus::Completed,
            output: output.join("\n"),
            ..ToolCall::new("t1", "Run the tests")
        }),
    );
    let (header, _, expanded) = the_card(&harness);
    assert_eq!(expanded, Some(false), "a long output starts folded");
    assert!(!harness.text().contains("line 30"));

    assert!(harness.click(header));
    assert_eq!(the_card(&harness).2, Some(true));
    assert!(harness.text().contains("line 30"));

    harness.press(header, NamedKey::Enter);
    assert_eq!(the_card(&harness).2, Some(false), "Enter folds it again");
    assert!(!harness.text().contains("line 30"));
    harness.press(header, NamedKey::Enter);
    assert_eq!(the_card(&harness).2, Some(true), "and unfolds it");

    update(
        &harness,
        &turn,
        &Update::ToolCallUpdate(ToolCallUpdate {
            title: Some("Run the tests again".into()),
            ..ToolCallUpdate::new("t1")
        }),
    );
    assert_eq!(
        the_card(&harness).2,
        Some(true),
        "the person's choice outlives an update"
    );
}

#[test]
fn a_failed_call_says_so() {
    let (harness, turn) = answering();
    update(
        &harness,
        &turn,
        &Update::ToolCall(ToolCall::new("t1", "bash: make")),
    );
    update(
        &harness,
        &turn,
        &Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::Failed),
            kind: Some(ToolKind::Execute),
            output: Some("make: *** No rule to make target".into()),
            ..ToolCallUpdate::new("t1")
        }),
    );
    let (_, label, _) = the_card(&harness);
    assert_eq!(label, "Command: bash: make — failed");
    let text = harness.text();
    assert!(text.contains("✕") && text.contains("No rule"), "{text}");
    let card = with_class(&harness, "sk-tool")[0];
    let state = harness
        .window
        .dom
        .tree()
        .attribute(card, AttrName::new("data-status"));
    assert_eq!(state.as_deref(), Some("failed"));
}

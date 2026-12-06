// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The context usage gauge of the conversation view (#62), driven by the `usage:changed` events
//! of the scripted service: hidden while the size is unknown, shown with its value, following
//! each report, and what a screen reader is told.

mod support;

use std::rc::Rc;
use std::sync::{Arc, Mutex};

use sidekicks_app::conversation::{
    ChannelEvent, Conversations, ScriptedConversations, StopReason, Turn, Update, Usage,
};
use sidekicks_app::events::channel;
use sidekicks_ui::conversation::ConversationViewProps;
use sidekicks_ui::i18n::{Language, provide_language};
use sidekicks_ui::theme::SidekicksThemeProps;
use support::Harness;
use zgui::prelude::*;
use zgui::view;
use zgui::vocab::Role;

/// The view in `language`, a message already sent: the turn that answers it.
fn answering(language: RwSignal<Language>) -> (Harness, Turn) {
    let turns: Arc<Mutex<Vec<Turn>>> = Arc::default();
    let started = turns.clone();
    let harness = Harness::mount(move || {
        provide_language(language);
        let (emitter, receiver) = channel::<ChannelEvent>();
        let service = ScriptedConversations::new("alice", Arc::new(emitter), move |turn| {
            started.lock().unwrap().push(turn);
        });
        service.send("general", "Hello");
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

fn report(harness: &Harness, turn: &Turn, used: u64, size: u64) {
    assert!(turn.update(&Update::Usage(Usage { used, size })));
    harness.frame();
}

/// The gauge's bar, if shown.
fn gauge(harness: &Harness) -> Option<support::Node> {
    let bars = harness.by_role(Role::ProgressIndicator);
    assert!(bars.len() <= 1, "one gauge at most");
    bars.first().copied()
}

#[test]
fn the_gauge_shows_the_reported_usage() {
    let (harness, turn) = answering(RwSignal::new(Language::English));
    assert_eq!(gauge(&harness), None, "nothing reported yet");
    report(&harness, &turn, 53_000, 200_000);
    let text = harness.text();
    assert!(text.contains("context: 27 % (53k / 200k)"), "{text}");
    assert!(gauge(&harness).is_some());
}

#[test]
fn the_gauge_follows_each_report_and_stays_after_the_answer() {
    let (harness, turn) = answering(RwSignal::new(Language::English));
    report(&harness, &turn, 53_000, 200_000);
    report(&harness, &turn, 150_000, 200_000);
    let text = harness.text();
    assert!(text.contains("context: 75 % (150k / 200k)"), "{text}");
    assert!(!text.contains("27 %"), "{text}");
    turn.finish(StopReason::EndTurn);
    let text = harness.text();
    assert!(text.contains("context: 75 %"), "{text}");
}

#[test]
fn the_gauge_is_hidden_while_the_size_is_unknown() {
    let (harness, turn) = answering(RwSignal::new(Language::English));
    report(&harness, &turn, 53_000, 0);
    assert_eq!(gauge(&harness), None);
    assert!(!harness.text().contains("context"));
    report(&harness, &turn, 53_000, 200_000);
    assert!(gauge(&harness).is_some());
    report(&harness, &turn, 60_000, 0);
    assert_eq!(gauge(&harness), None, "an unknown size hides it again");
}

#[test]
fn a_screen_reader_hears_its_name_and_value() {
    let language = RwSignal::new(Language::English);
    let (harness, turn) = answering(language);
    report(&harness, &turn, 53_000, 200_000);
    let bar = gauge(&harness).expect("the gauge");
    let semantics = || harness.window.dom.tree().semantics(bar).expect("semantics");
    assert_eq!(harness.by_label("Context of alice"), Some(bar));
    assert_eq!(
        semantics().value.as_deref(),
        Some("context: 27 % (53k / 200k)")
    );
    assert_eq!(semantics().numeric.value, Some(27.0));
    assert_eq!(semantics().numeric.max, Some(100.0));
    assert_eq!(
        semantics().description.as_deref(),
        Some("Share of the agent's conversation memory already used")
    );

    language.set(Language::French);
    harness.frame();
    assert_eq!(harness.by_label("Contexte de alice"), Some(bar));
    assert_eq!(
        semantics().value.as_deref(),
        Some("contexte : 27 % (53k / 200k)")
    );
}

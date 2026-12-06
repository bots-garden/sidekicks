// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The status bar and the Logs panel (issue #50), over a fake agent service and a real event bus.

mod support;

use std::sync::{Arc, Mutex, PoisonError};

use sidekicks_app::agents::{AgentService, AgentSummary, LogWatching};
use sidekicks_app::events::{
    AgentLog, AgentState, AgentStatus, ChannelEmitter, CoreEvent, Emitter, channel,
};
use sidekicks_ui::agents::{Agents, LogsPanelProps, status_line};
use sidekicks_ui::bridge::drain_events;
use sidekicks_ui::i18n::{Language, provide_language};
use sidekicks_ui::shell::{Layout, ShellProps, default_panels};
use sidekicks_ui::theme::SidekicksThemeProps;
use support::Harness;
use zgui::prelude::*;
use zgui::view;

/// Agents that never run; it records which logs are watched right now.
#[derive(Default)]
struct Fake {
    watched: Arc<Mutex<Vec<String>>>,
}

/// One watch of the fake: removes its agent from the watched ones when dropped.
struct Watch {
    agent: String,
    watched: Arc<Mutex<Vec<String>>>,
}

impl Drop for Watch {
    fn drop(&mut self) {
        let mut watched = self.watched.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(index) = watched.iter().position(|agent| *agent == self.agent) {
            watched.remove(index);
        }
    }
}

impl AgentService for Fake {
    fn agents(&self) -> Vec<AgentSummary> {
        let mut bob = AgentSummary::new("bob");
        bob.title = "Bob".into();
        let mut alice = AgentSummary::new("alice");
        alice.title = "Alice".into();
        vec![alice, bob]
    }

    fn watch_log(&self, agent: &str) -> Option<LogWatching> {
        self.watched
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(agent.to_owned());
        let watch = Watch {
            agent: agent.to_owned(),
            watched: self.watched.clone(),
        };
        Some(LogWatching::new(vec![format!("{agent} kept line")], watch))
    }

    fn start(&self, _agent: &str) {}

    fn stop(&self, _agent: &str) {}

    fn restart(&self, _agent: &str) {}
}

struct Mounted {
    harness: Harness,
    emitter: ChannelEmitter<CoreEvent>,
    watched: Arc<Mutex<Vec<String>>>,
    layout: RwSignal<Layout>,
    language: RwSignal<Language>,
}

impl Mounted {
    fn watched(&self) -> Vec<String> {
        self.watched
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn emit(&self, event: CoreEvent) {
        self.emitter.emit(event);
        self.harness.frame();
    }

    fn status(&self) -> String {
        let tree = self.harness.window.dom.tree();
        let status = self.harness.by_role(zgui::vocab::Role::Status)[0];
        self.harness.frame();
        tree.text_content(status)
    }
}

fn mounted() -> Mounted {
    let fake = Fake::default();
    let watched = fake.watched.clone();
    let (emitter, receiver) = channel::<CoreEvent>();
    let mut signals = None;
    let harness = Harness::mount(|| {
        let language = RwSignal::new(Language::English);
        provide_language(language);
        let agents = Agents::new(Arc::new(fake)).provide();
        drain_events(receiver, move |batch| agents.apply(&batch));
        let layout = RwSignal::new(Layout::default());
        signals = Some((layout, language));
        let status = Signal::derive(status_line(|| Some("config.yaml".to_owned())));
        view! {
            SidekicksTheme {
                Shell(registry = default_panels(), layout = layout, status = status) {
                    text {"The centre"}
                }
            }
        }
    });
    let (layout, language) = signals.expect("mounted");
    Mounted {
        harness,
        emitter,
        watched,
        layout,
        language,
    }
}

fn state(agent: &str, status: AgentStatus) -> CoreEvent {
    CoreEvent::AgentState(AgentState::new(agent, status))
}

#[test]
fn the_status_bar_follows_the_agents_states() {
    let mounted = mounted();
    assert_eq!(
        mounted.status(),
        "● 0 active agents · Configuration: config.yaml"
    );
    mounted.emit(state("alice", AgentStatus::Starting));
    assert_eq!(
        mounted.status(),
        "● 1 active agent · Configuration: config.yaml"
    );
    mounted.emit(state("bob", AgentStatus::Busy));
    mounted.emit(state("alice", AgentStatus::Ready));
    assert!(mounted.status().starts_with("● 2 active agents"));
    mounted.emit(CoreEvent::AgentState(AgentState::failed("bob", "crashed")));
    assert_eq!(
        mounted.status(),
        "● 1 active agent · 1 in error · Configuration: config.yaml"
    );
}

#[test]
fn the_status_bar_follows_the_language() {
    let mounted = mounted();
    mounted.emit(state("alice", AgentStatus::Ready));
    mounted.language.set(Language::French);
    assert_eq!(
        mounted.status(),
        "● 1 agent actif · Configuration : config.yaml"
    );
}

#[test]
fn the_log_is_watched_only_while_the_logs_panel_is_shown() {
    let mounted = mounted();
    assert_eq!(
        mounted.watched(),
        Vec::<String>::new(),
        "the Channels panel is shown"
    );

    mounted.harness.click_label("Logs");
    assert_eq!(mounted.watched(), ["alice"], "the first agent's log");
    assert!(mounted.harness.text().contains("alice kept line"));

    mounted.harness.click_label("Agents");
    assert_eq!(
        mounted.watched(),
        Vec::<String>::new(),
        "hidden: the watch is dropped"
    );
}

#[test]
fn new_lines_stream_into_the_log_shown() {
    let mounted = mounted();
    mounted.harness.click_label("Logs");
    mounted.emit(CoreEvent::AgentLog(AgentLog::new("alice", "thinking")));
    mounted.emit(CoreEvent::AgentLog(AgentLog::new("bob", "not shown")));
    let text = mounted.harness.text();
    assert!(text.contains("thinking"), "{text}");
    assert!(!text.contains("not shown"), "{text}");
}

#[test]
fn choosing_an_agent_moves_the_watch_to_its_log() {
    let mounted = mounted();
    mounted.harness.click_label("Logs");
    assert!(
        mounted.harness.click_label("Bob"),
        "the click reached no handler"
    );
    assert_eq!(mounted.watched(), ["bob"]);
    let text = mounted.harness.text();
    assert!(
        text.contains("bob kept line") && !text.contains("alice kept line"),
        "{text}"
    );
}

#[test]
fn enter_on_an_agent_button_chooses_its_log() {
    let mounted = mounted();
    mounted.harness.click_label("Logs");
    let bob = mounted.harness.by_label("Bob").expect("Bob's button");
    mounted.harness.press(bob, NamedKey::Enter);
    assert_eq!(mounted.watched(), ["bob"]);
}

#[test]
fn folding_the_dock_stops_the_watch() {
    let mounted = mounted();
    mounted.harness.click_label("Logs");
    assert_eq!(mounted.watched().len(), 1);
    mounted.layout.update(|layout| layout.collapsed = true);
    mounted.harness.frame();
    assert_eq!(mounted.watched(), Vec::<String>::new());
}

#[test]
fn an_empty_log_says_so() {
    let fake = EmptyLogs;
    let harness = Harness::mount(|| {
        let _agents = Agents::new(Arc::new(fake)).provide();
        view! { LogsPanel() }
    });
    assert!(harness.text().contains("Nothing yet"), "{}", harness.text());
}

struct EmptyLogs;

impl AgentService for EmptyLogs {
    fn agents(&self) -> Vec<AgentSummary> {
        vec![AgentSummary::new("alice")]
    }

    fn watch_log(&self, _agent: &str) -> Option<LogWatching> {
        Some(LogWatching::new(Vec::new(), ()))
    }

    fn start(&self, _agent: &str) {}

    fn stop(&self, _agent: &str) {}

    fn restart(&self, _agent: &str) {}
}

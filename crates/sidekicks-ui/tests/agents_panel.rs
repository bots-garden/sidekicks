// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The Agents panel (issue #51), over a fake agent service and a real event bus.

mod support;

use std::sync::{Arc, Mutex, PoisonError};

use sidekicks_app::agents::{AgentService, AgentSummary, LogWatching};
use sidekicks_app::events::{
    AgentProgress, AgentState, AgentStatus, ChannelEmitter, ConfigChanged, CoreEvent, Emitter,
    StartStep, channel,
};
use sidekicks_ui::agents::{Agents, AgentsPanelProps};
use sidekicks_ui::bridge::drain_events;
use sidekicks_ui::i18n::{Language, provide_language};
use support::Harness;
use zgui::prelude::*;
use zgui::view;

/// The error state of an agent whose runtime is `local` (`sidekicks_agents::unsupported_runtime`).
const UNSUPPORTED: &str = "This agent uses the runtime \"local\", which Sidekicks does not run: \
    only agents in Docker sandboxes are supported (runtime: type: sbx). Its entry is kept in the \
    configuration as written.";

/// Three agents, and those of `more`; it records what it is asked to do.
#[derive(Default)]
struct Fake {
    calls: Arc<Mutex<Vec<String>>>,
    more: Arc<Mutex<Vec<AgentSummary>>>,
}

impl Fake {
    fn call(&self, what: &str, agent: &str) {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(format!("{what} {agent}"));
    }
}

impl AgentService for Fake {
    fn agents(&self) -> Vec<AgentSummary> {
        let mut claude = AgentSummary::new("claude");
        claude.title = "Claude".into();
        claude.icon = Some("logo:claude".into());
        let mut garfield = AgentSummary::new("garfield");
        garfield.title = "Garfield".into();
        garfield.icon = Some("🐮".into());
        let mut old = AgentSummary::new("old");
        old.title = "Hélène".into();
        old.status = AgentStatus::Error;
        old.error = Some(UNSUPPORTED.into());
        let mut agents = vec![claude, garfield, old];
        agents.extend(
            self.more
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone(),
        );
        agents
    }

    fn watch_log(&self, _agent: &str) -> Option<LogWatching> {
        None
    }

    fn start(&self, agent: &str) {
        self.call("start", agent);
    }

    fn stop(&self, agent: &str) {
        self.call("stop", agent);
    }

    fn restart(&self, agent: &str) {
        self.call("restart", agent);
    }
}

struct Mounted {
    harness: Harness,
    emitter: ChannelEmitter<CoreEvent>,
    agents: Agents,
    calls: Arc<Mutex<Vec<String>>>,
    more: Arc<Mutex<Vec<AgentSummary>>>,
    language: RwSignal<Language>,
}

impl Mounted {
    fn emit(&self, event: CoreEvent) {
        self.emitter.emit(event);
        self.harness.frame();
    }

    fn calls(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn has_class(&self, class: &str) -> bool {
        let tree = self.harness.window.dom.tree();
        self.harness
            .nodes()
            .into_iter()
            .any(|node| tree.classes(node).iter().any(|each| each.as_ref() == class))
    }
}

fn mounted() -> Mounted {
    let fake = Fake::default();
    let calls = fake.calls.clone();
    let more = fake.more.clone();
    let (emitter, receiver) = channel::<CoreEvent>();
    let mut handles = None;
    let harness = Harness::mount(|| {
        let language = RwSignal::new(Language::English);
        provide_language(language);
        let agents = Agents::new(Arc::new(fake)).provide();
        drain_events(receiver, move |batch| agents.apply(&batch));
        handles = Some((agents, language));
        view! { AgentsPanel() }
    });
    let (agents, language) = handles.expect("mounted");
    Mounted {
        harness,
        emitter,
        agents,
        calls,
        more,
        language,
    }
}

/// `config:changed` for the agents of the fake, with `restart` to restart.
fn config_changed(restart: &[&str]) -> CoreEvent {
    CoreEvent::ConfigChanged(ConfigChanged {
        path: "/team/config.yaml".into(),
        valid: true,
        problems: Vec::new(),
        agents: Vec::new(),
        channels: Vec::new(),
        restart_to_apply: restart.iter().map(|name| (*name).to_owned()).collect(),
    })
}

#[test]
fn every_agent_is_listed_with_its_title_and_state() {
    let mounted = mounted();
    let text = mounted.harness.text();
    for part in [
        "Agents (3)",
        "Claude",
        "Garfield",
        "Hélène",
        "stopped",
        "error",
    ] {
        assert!(text.contains(part), "{part:?} in {text:?}");
    }
    assert!(
        text.contains("This agent uses the runtime local, which Sidekicks does not run"),
        "the error is shown in plain words: {text}"
    );
}

#[test]
fn the_error_says_what_to_do_and_is_an_alert() {
    let mounted = mounted();
    let text = mounted.harness.text();
    assert!(
        text.contains("Describe the agent with an sbxenv.yaml"),
        "what to do: {text}"
    );
    let alerts = mounted.harness.by_role(zgui::vocab::Role::Alert);
    assert_eq!(alerts.len(), 1, "one agent in error");
    assert!(mounted.harness.click_label("Technical details"));
    assert_eq!(mounted.harness.expanded("Technical details"), Some(true));
    assert!(
        mounted
            .harness
            .text()
            .contains("Its entry is kept in the configuration as written."),
        "the raw text, unfolded"
    );
    mounted.language.set(Language::French);
    let text = mounted.harness.text();
    assert!(
        text.contains("Cet agent utilise le runtime local"),
        "{text}"
    );
}

#[test]
fn clicking_an_agent_asks_for_its_direct_conversation() {
    let mounted = mounted();
    assert_eq!(mounted.agents.direct(), None);
    assert!(
        mounted
            .harness
            .click_label("Open the conversation with Garfield")
    );
    assert_eq!(mounted.agents.direct().as_deref(), Some("garfield"));
    assert!(mounted.has_class("sk-selected"), "the row is highlighted");
    mounted.agents.close_direct();
    mounted.harness.frame();
    assert!(!mounted.has_class("sk-selected"));
}

#[test]
fn the_list_folds_and_unfolds() {
    let mounted = mounted();
    let fold = "Fold or unfold the list of agents";
    let expanded = |mounted: &Mounted| {
        let button = mounted.harness.by_label(fold).expect("the fold button");
        mounted
            .harness
            .window
            .dom
            .tree()
            .semantics(button)
            .and_then(|s| s.expanded)
    };
    assert_eq!(expanded(&mounted), Some(true));
    mounted.harness.click_label(fold);
    assert_eq!(expanded(&mounted), Some(false));
    assert!(!mounted.harness.text().contains("Garfield"));
    let button = mounted.harness.by_label(fold).expect("the fold button");
    mounted.harness.press(button, NamedKey::Enter);
    assert!(mounted.harness.text().contains("Garfield"));
}

#[test]
fn the_state_follows_the_events_with_the_step_of_a_start() {
    let mounted = mounted();
    mounted.emit(CoreEvent::AgentState(AgentState::new(
        "claude",
        AgentStatus::Starting,
    )));
    assert!(mounted.harness.text().contains("starting…"));
    mounted.emit(CoreEvent::AgentProgress(AgentProgress {
        agent: "claude".into(),
        step: StartStep::Preparing,
        line: String::new(),
        since: std::time::SystemTime::now(),
    }));
    assert!(mounted.harness.text().contains("creating its sandbox…"));
    mounted.emit(CoreEvent::AgentState(AgentState::new(
        "claude",
        AgentStatus::Ready,
    )));
    let text = mounted.harness.text();
    assert!(
        text.contains("ready") && !text.contains("sandbox…"),
        "{text}"
    );
}

#[test]
fn the_actions_follow_the_state() {
    let mounted = mounted();
    assert!(mounted.harness.click_label("Start Claude"));
    assert!(mounted.harness.by_label("Stop Claude").is_none());
    mounted.emit(CoreEvent::AgentState(AgentState::new(
        "claude",
        AgentStatus::Busy,
    )));
    assert!(mounted.harness.by_label("Start Claude").is_none());
    assert!(mounted.harness.click_label("Restart Claude"));
    assert!(mounted.harness.click_label("Stop Claude"));
    assert!(
        mounted.harness.click_label("Start Hélène"),
        "an agent in error can be started"
    );
    assert_eq!(
        mounted.calls(),
        ["start claude", "restart claude", "stop claude", "start old"]
    );
}

#[test]
fn the_folder_button_asks_for_the_agent_view() {
    let mounted = mounted();
    assert!(mounted.harness.click_label("Open the folder of Claude"));
    assert_eq!(mounted.agents.agent_view().as_deref(), Some("claude"));
}

#[test]
fn avatars_are_a_logo_an_emoji_or_a_letter() {
    let mounted = mounted();
    let text = mounted.harness.text();
    assert!(mounted.has_class("sk-avatar-logo"), "Claude's logo");
    assert!(text.contains('🐮'), "Garfield's emoji: {text}");
    assert!(mounted.has_class("sk-avatar-letter"), "Hélène's letter");
    assert!(text.contains('H'), "{text}");
}

#[test]
fn the_texts_follow_the_language() {
    let mounted = mounted();
    mounted.language.set(Language::French);
    let text = mounted.harness.text();
    assert!(text.contains("arrêté") && text.contains("erreur"), "{text}");
    assert!(
        mounted
            .harness
            .by_label("Ouvrir la conversation avec Claude")
            .is_some()
    );
    assert!(mounted.harness.by_role(zgui::vocab::Role::Button).len() > 3);
}

#[test]
fn a_running_agent_changed_in_the_configuration_says_restart_to_apply_until_restarted() {
    let mounted = mounted();
    // The list is read again from the service (where Claude is listed stopped): the mark is
    // what the event says, whatever the state shown.
    mounted.emit(config_changed(&["claude"]));
    let text = mounted.harness.text();
    assert!(
        text.contains("Claude📂▶stopped · restart to apply changes"),
        "{text}"
    );
    assert!(
        !text.contains("Garfield📂▶stopped ·"),
        "only Claude: {text}"
    );
    assert!(mounted.agents.is_outdated("claude"));
    mounted.language.set(Language::French);
    let text = mounted.harness.text();
    assert!(
        text.contains("à redémarrer pour appliquer les changements"),
        "{text}"
    );

    mounted.emit(CoreEvent::AgentState(AgentState::new(
        "claude",
        AgentStatus::Starting,
    )));
    assert!(!mounted.agents.is_outdated("claude"), "restarted");
    assert!(!mounted.harness.text().contains("redémarrer"));
}

#[test]
fn the_list_follows_config_changed() {
    let mounted = mounted();
    let mut dave = AgentSummary::new("dave");
    dave.title = "Dave".into();
    mounted
        .more
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(dave);
    assert!(!mounted.harness.text().contains("Dave"));
    mounted.emit(config_changed(&[]));
    let text = mounted.harness.text();
    assert!(
        text.contains("Agents (4)") && text.contains("Dave"),
        "{text}"
    );
}

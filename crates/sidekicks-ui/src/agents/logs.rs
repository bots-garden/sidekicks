// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`LogsPanel`]: the last lines an agent wrote on its standard error, streamed while the panel
//! is shown.

use sidekicks_app::agents::{AgentSummary, LogWatching};
use zgui::prelude::*;
use zgui::reactive::RenderEffect;
use zgui_ui::prelude::*;

use super::state::{Agents, LogLine, use_agents};
use super::style;
use crate::i18n::{Text, current_language, tr};

/// The Logs panel: a button per agent to choose whose log is shown (the first agent at first),
/// then that log, which grows as the agent writes.
///
/// The log is watched only while the panel is mounted: the agent manager emits `agent:log` for
/// it then, and stops when the panel is hidden (another panel chosen, the dock folded). Without
/// [`Agents`] provided above it, the panel says there is no agent.
#[component]
#[must_use]
pub fn LogsPanel() -> impl IntoView {
    install_stylesheet(style::SHEET, style::CSS);
    match use_agents() {
        Some(agents) => logs_of(agents),
        None => AnyView::new(view! { text(class = "sk-placeholder") {{tr(Text::AgentsEmpty)}} }),
    }
}

/// The panel's content once the agents are known.
fn logs_of(agents: Agents) -> AnyView {
    let chosen = RwSignal::new(None::<String>);
    let shown = Memo::new(move |_| {
        let list = agents.list();
        chosen
            .get()
            .filter(|name| list.iter().any(|agent| &agent.name == name))
            .or_else(|| list.first().map(|agent| agent.name.clone()))
    });
    let watching = RenderEffect::new(move |previous: Option<Option<LogWatching>>| {
        // The previous watch ends before the next begins.
        drop(previous);
        agents.watch_log(shown.get().as_deref())
    });
    on_cleanup_local(move || {
        drop(watching);
        drop(agents.watch_log(None));
    });
    let log_label = Text::LogLines.render(current_language(), &[]);
    AnyView::new(view! {
        column(class = "sk-logs") {
            row(class = "sk-logs-agents", a11y:label = tr(Text::LogsOf)) {
                for agent in move || agents.list(), key = |agent: &AgentSummary| agent.name.clone() {
                    {agent_button(&agent, chosen, shown)}
                }
            }
            ScrollArea(label = log_label, class = "sk-log") {
                if move || agents.shown_log().lines.is_empty() {
                    text(class = "sk-log-empty") {{tr(Text::LogsEmpty)}}
                } else {
                    for line in move || agents.shown_log().lines, key = |line: &LogLine| line.number {
                        text(class = "sk-log-line") {{line.text}}
                    }
                }
            }
        }
    })
}

/// The button that shows the log of `agent`.
fn agent_button(
    agent: &AgentSummary,
    chosen: RwSignal<Option<String>>,
    shown: Memo<Option<String>>,
) -> AnyView {
    let name = agent.name.clone();
    let mine = {
        let name = name.clone();
        move || shown.get().as_deref() == Some(name.as_str())
    };
    let on = mine.clone();
    let title = agent.title.clone();
    AnyView::new(view! {
        Button(
            variant = ButtonVariant::Ghost,
            size = ButtonSize::Sm,
            class:sk-chosen = mine,
            a11y:label = title.clone(),
            a11y:toggled_on = on,
            on:click = move |_| chosen.set(Some(name.clone())),
        ) {{title}}
    })
}

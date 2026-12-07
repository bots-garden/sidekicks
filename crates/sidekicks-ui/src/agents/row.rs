// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! One row of the Agents panel: state dot, avatar and title (the direct conversation), state,
//! actions, error in plain words ([`ErrorText`](crate::errors::ErrorText)).

use sidekicks_app::agents::AgentSummary;
use sidekicks_app::events::{AgentStatus, StartStep};
use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::avatar_view::avatar_view;
use super::state::Agents;
use crate::errors::{ErrorTextProps, explain};
use crate::i18n::{Text, current_language, tr_with};

/// The text of a state, or of the step of a start.
fn state_text(status: AgentStatus, step: Option<StartStep>) -> Text {
    match (status, step) {
        (AgentStatus::Starting, Some(StartStep::Checking)) => Text::StepChecking,
        (AgentStatus::Starting, Some(StartStep::Preparing)) => Text::StepPreparing,
        (AgentStatus::Starting, _) => Text::StateStarting,
        (AgentStatus::Stopped, _) => Text::StateStopped,
        (AgentStatus::Ready, _) => Text::StateReady,
        (AgentStatus::Busy, _) => Text::StateBusy,
        (AgentStatus::Error, _) => Text::StateError,
    }
}

/// The name of a state, for the style sheet (`data-state`).
fn state_name(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Stopped => "stopped",
        AgentStatus::Starting => "starting",
        AgentStatus::Ready => "ready",
        AgentStatus::Busy => "busy",
        AgentStatus::Error => "error",
    }
}

/// The row of `agent`; its state, error and actions follow `agents`.
pub(super) fn agent_row(agents: Agents, agent: &AgentSummary) -> AnyView {
    let name = agent.name.clone();
    let title = agent.title.clone();
    let status = {
        let name = name.clone();
        move || agents.status(&name).unwrap_or(AgentStatus::Stopped)
    };
    let selected = {
        let name = name.clone();
        move || agents.direct().as_deref() == Some(name.as_str())
    };
    let state = {
        let (name, status) = (name.clone(), status.clone());
        move || {
            let language = current_language();
            let state = state_text(status(), agents.step(&name)).render(language, &[]);
            if agents.is_outdated(&name) {
                let restart = Text::AgentRestartToApply.render(language, &[]);
                format!("{state} · {restart}")
            } else {
                state
            }
        }
    };
    let error = {
        let name = name.clone();
        Signal::derive(move || agents.error(&name).as_deref().map(explain))
    };
    let dot = status.clone();
    let open = name.clone();
    let avatar = avatar_view(agent.icon.as_deref(), &agent.title, &agent.name);
    let buttons = actions(agents, &name, &title, status);
    let open_label = tr_with(Text::AgentOpen, vec![("agent", title.clone())]);
    AnyView::new(view! {
        column(class = "sk-agent", class:sk-selected = selected) {
            row(class = "sk-agent-line") {
                box(class = "sk-dot", attr:data-state = move || Some(state_name(dot()).to_owned()), a11y:hidden = true) {}
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Sm,
                    class = "sk-agent-open",
                    a11y:label = open_label,
                    on:click = move |_| agents.open_direct(&open),
                ) {
                    {avatar}
                    text {{title}}
                }
                {buttons}
            }
            text(class = "sk-agent-state") {{state}}
            column(class = "sk-agent-error") {
                ErrorText(error = error, alert = true)
            }
        }
    })
}

/// The buttons of a row: the agent's folder, then start, or restart and stop.
fn actions(
    agents: Agents,
    name: &str,
    title: &str,
    status: impl Fn() -> AgentStatus + Clone + Send + Sync + 'static,
) -> AnyView {
    let label = |text: Text| tr_with(text, vec![("agent", title.to_owned())]);
    let (folder, start, restart, stop) = (
        label(Text::AgentFolder),
        label(Text::AgentStart),
        label(Text::AgentRestart),
        label(Text::AgentStop),
    );
    let (view_name, start_name, restart_name, stop_name) = (
        name.to_owned(),
        name.to_owned(),
        name.to_owned(),
        name.to_owned(),
    );
    AnyView::new(view! {
        row(class = "sk-agent-actions") {
            Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm, a11y:label = folder,
                on:click = move |_| agents.open_agent_view(&view_name)) {"📂"}
            if move || matches!(status(), AgentStatus::Stopped | AgentStatus::Error) {
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm, a11y:label = start.clone(),
                    on:click = { let name = start_name.clone(); move |_| agents.start(&name) }) {"▶"}
            } else {
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm, a11y:label = restart.clone(),
                    on:click = { let name = restart_name.clone(); move |_| agents.restart(&name) }) {"↻"}
                Button(variant = ButtonVariant::Ghost, size = ButtonSize::IconSm, a11y:label = stop.clone(),
                    on:click = { let name = stop_name.clone(); move |_| agents.stop(&name) }) {"■"}
            }
        }
    })
}

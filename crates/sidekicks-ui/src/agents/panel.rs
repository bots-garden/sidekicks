// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`AgentsPanel`]: the agents of the configuration, with their avatar, their state and their
//! actions; clicking one asks for its direct conversation.

use sidekicks_app::agents::AgentSummary;
use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::row::agent_row;
use super::state::{Agents, use_agents};
use super::style;
use crate::i18n::{Text, tr};

/// The Agents panel: a button that folds the list, then one row per agent, in the order of the
/// configuration. A row shows the agent's state (and, while it starts, the step it is at), its
/// error when it has one, and its actions: open its folder, start it, or restart and stop it.
/// Clicking its avatar or title asks for its direct conversation ([`Agents::direct`]).
///
/// Without [`Agents`] provided above it, the panel says there is no agent.
#[component]
#[must_use]
pub fn AgentsPanel() -> impl IntoView {
    install_stylesheet(style::SHEET, style::CSS);
    match use_agents() {
        Some(agents) => agents_list(agents),
        None => AnyView::new(view! { text(class = "sk-placeholder") {{tr(Text::AgentsEmpty)}} }),
    }
}

/// The fold button and the list.
fn agents_list(agents: Agents) -> AnyView {
    let open = RwSignal::new(true);
    let label = tr(Text::AgentsCount);
    let heading = move || {
        let arrow = if open.get() { "▾" } else { "▸" };
        let count = agents.list().len().to_string();
        format!("{arrow} {}", label().replace("{count}", &count))
    };
    AnyView::new(view! {
        column(class = "sk-agents") {
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Sm,
                class = "sk-agents-fold",
                a11y:label = tr(Text::AgentsFold),
                a11y:expanded = move || open.get(),
                on:click = move |_| open.update(|open| *open = !*open),
            ) {{heading}}
            if move || open.get() && agents.list().is_empty() {
                text(class = "sk-placeholder") {{tr(Text::AgentsEmpty)}}
            }
            if move || open.get() {
                column(class = "sk-agents-list", a11y:label = tr(Text::AgentsList)) {
                    for agent in move || agents.list(), key = |agent: &AgentSummary| agent.name.clone() {
                        {agent_row(agents, &agent)}
                    }
                }
            }
        }
    })
}

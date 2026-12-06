// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The four panels of the dock (Channels, Agents, Settings, Logs). Their content comes with
//! their issues; until then each says what it will hold. The Agents and Logs panels
//! are [`AgentsPanel`](crate::agents::AgentsPanel) and [`LogsPanel`](crate::agents::LogsPanel).

use zgui::prelude::*;

use super::registry::{Panel, PanelRegistry};
use crate::agents::{AgentsPanelProps, LogsPanelProps};
use crate::i18n::{Text, tr};
use crate::settings::SettingsPanelProps;

fn placeholder(text: Text) -> AnyView {
    AnyView::new(view! { text(class = "sk-placeholder") {{tr(text)}} })
}

fn channels() -> AnyView {
    placeholder(Text::ChannelsPlaceholder)
}

fn agents() -> AnyView {
    AnyView::new(view! { AgentsPanel() })
}

fn settings() -> AnyView {
    AnyView::new(view! { SettingsPanel() })
}

fn logs() -> AnyView {
    AnyView::new(view! { LogsPanel() })
}

/// The dock's panels, in their order.
///
/// # Panics
///
/// Never: the built-in panels have distinct, non-empty ids (a test registers them).
///
/// ```
/// let registry = sidekicks_ui::shell::default_panels();
/// let ids: Vec<_> = registry.iter().map(|panel| panel.id).collect();
/// assert_eq!(ids, ["channels", "agents", "settings", "logs"]);
/// ```
#[must_use]
pub fn default_panels() -> PanelRegistry {
    let mut registry = PanelRegistry::new();
    for panel in [
        Panel {
            id: "channels",
            title: Text::PanelChannels,
            icon: "#",
            view: channels,
        },
        Panel {
            id: "agents",
            title: Text::PanelAgents,
            icon: "◎",
            view: agents,
        },
        Panel {
            id: "settings",
            title: Text::PanelSettings,
            icon: "⚙",
            view: settings,
        },
        Panel {
            id: "logs",
            title: Text::PanelLogs,
            icon: "≡",
            view: logs,
        },
    ] {
        registry
            .register(panel)
            .expect("the built-in panels have distinct ids");
    }
    registry
}

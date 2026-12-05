// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The four panels of the dock (Channels, Agents, Settings, Logs). Their content comes with
//! their issues; until then each says what it will hold.

use zgui::prelude::*;

use super::registry::{Panel, PanelRegistry};

fn placeholder(text: &'static str) -> AnyView {
    AnyView::new(view! { text(class = "sk-placeholder") {{text}} })
}

fn channels() -> AnyView {
    placeholder("The channels of this configuration will be listed here.")
}

fn agents() -> AnyView {
    placeholder("The agents of this configuration and their state will be listed here.")
}

fn settings() -> AnyView {
    placeholder("The configuration file will be edited here.")
}

fn logs() -> AnyView {
    placeholder("What the agents write on their standard error will be shown here.")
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
            title: "Channels",
            icon: "#",
            view: channels,
        },
        Panel {
            id: "agents",
            title: "Agents",
            icon: "◎",
            view: agents,
        },
        Panel {
            id: "settings",
            title: "Settings",
            icon: "⚙",
            view: settings,
        },
        Panel {
            id: "logs",
            title: "Logs",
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

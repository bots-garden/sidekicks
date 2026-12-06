// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`DockBar`]: the column of panel buttons at the left edge, and the button that folds the dock.

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::layout::Layout;
use super::registry::PanelRegistry;
use crate::i18n::{Text, tr};

/// One button per registered panel (it shows that panel, and unfolds the dock), then the fold
/// button at the bottom.
#[component]
#[must_use]
pub fn DockBar(
    /// The panels to offer.
    registry: PanelRegistry,
    /// The layout the buttons change.
    layout: RwSignal<Layout>,
) -> impl IntoView {
    let panels = registry.into_panels();
    view! {
        column(class = "sk-dock-bar", a11y:label = tr(Text::DockPanels)) {
            for panel in move || panels.clone(), key = |panel: &super::Panel| panel.id {
                Button(
                    variant = ButtonVariant::Ghost,
                    size = ButtonSize::Icon,
                    a11y:label = tr(panel.title),
                    on:click = move |_| layout.update(|layout| {
                        panel.id.clone_into(&mut layout.panel);
                        layout.collapsed = false;
                    }),
                ) {{panel.icon}}
            }
            box(class = "sk-dock-bar-spacer") {}
            Button(
                variant = ButtonVariant::Ghost,
                size = ButtonSize::Icon,
                a11y:label = tr(Text::FoldDock),
                on:click = move |_| layout.update(|layout| layout.collapsed = !layout.collapsed),
            ) {{move || if layout.get().collapsed { "»" } else { "«" }}}
        }
    }
}

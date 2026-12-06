// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`ActivePanel`]: the panel the layout names, with its title.

use zgui::prelude::*;

use super::layout::Layout;
use super::registry::PanelRegistry;
use crate::i18n::tr;

/// Shows the panel `layout` names (the first one when the saved id is no longer registered).
#[component]
#[must_use]
pub fn ActivePanel(
    /// The panels.
    registry: PanelRegistry,
    /// The layout naming the panel to show.
    layout: RwSignal<Layout>,
) -> impl IntoView {
    let shown = move || {
        let wanted = layout.get().panel;
        registry
            .resolve(&wanted)
            .and_then(|id| registry.get(id).copied())
            .map(|panel| {
                view! {
                    column(class = "sk-panel", a11y:label = tr(panel.title)) {
                        text(class = "sk-panel-title") {{tr(panel.title)}}
                        {(panel.view)()}
                    }
                }
            })
    };
    view! { box(class = "sk-panel-host") {{shown}} }
}

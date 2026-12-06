// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`DockSplit`]: the unfolded dock panel and the centre, with the divider between them.

use zgui::prelude::*;
use zgui_ui::prelude::*;

use super::active_panel::ActivePanelProps;
use super::layout::{DOCK_RANGE, Layout};
use super::registry::PanelRegistry;
use crate::i18n::{Text, current_language};

/// The dock panel and the centre side by side; dragging the divider writes the dock's share
/// into `layout`.
///
/// Props: `registry`, the panels; `layout`, the dock's share at start and where moves are
/// written; `centre`, the centre of the window.
#[component]
#[must_use]
pub fn DockSplit(
    registry: PanelRegistry,
    layout: RwSignal<Layout>,
    centre: ChildrenFn,
) -> impl IntoView {
    let dock = layout.get_untracked().dock;
    let on_sizes = UnsyncCallback::new(move |sizes: Vec<f64>| {
        if let Some(share) = sizes.first().copied() {
            layout.update(|layout| layout.dock = share);
        }
    });
    view! {
        ResizablePanelGroup(label = Text::DockAndCentre.render(current_language(), &[]), on_change = on_sizes) {
            ResizablePanel(
                default_size = dock,
                min_size = DOCK_RANGE.0,
                max_size = DOCK_RANGE.1,
                label = Text::Dock.render(current_language(), &[]),
            ) {
                ActivePanel(registry = registry, layout = layout)
            }
            ResizableHandle(label = Text::ResizeDock.render(current_language(), &[]))
            ResizablePanel(default_size = 100.0 - dock, label = Text::Centre.render(current_language(), &[])) {
                column(class = "sk-centre") {{centre.view()}}
            }
        }
    }
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Shell`]: the window's layout, a Zed-like dock at the left, the centre, a status bar.

use zgui::prelude::*;

use super::dock_bar::DockBarProps;
use super::layout::Layout;
use super::registry::PanelRegistry;
use super::split::DockSplitProps;

/// The window's layout: the dock bar, the panel shown (resizable, foldable), the centre and the
/// status bar.
///
/// Props: `registry`, the panels of the dock; `layout`, read at start and written on every change
/// (saving it is the caller's job); `status`, the status line; and the children, the centre of
/// the window. On macOS the dock, the panel and the centre leave room at their top for the window
/// buttons drawn over a window without a title bar ([`title_bar_inset`](super::title_bar_inset)).
#[component]
#[must_use]
pub fn Shell(
    registry: PanelRegistry,
    layout: RwSignal<Layout>,
    #[prop(into)] status: Signal<String>,
    children: ChildrenFn,
) -> impl IntoView {
    let centre = children;
    let inset = format!("{}px", super::title_bar_inset());
    let bar_registry = registry.clone();
    let folded = centre.clone();
    view! {
        column(class = "sk-shell", var:--sk-title-bar-inset = inset) {
            row(class = "sk-body") {
                DockBar(registry = bar_registry, layout = layout)
                if move || layout.get().collapsed {
                    column(class = "sk-centre") {{folded.view()}}
                } else {
                    DockSplit(
                        registry = registry.clone(),
                        layout = layout,
                        centre = {
                            let centre = centre.clone();
                            move || centre.view()
                        },
                    )
                }
            }
            row(class = "sk-status-bar", a11y:role = Role::Status) {
                text {{move || status.get()}}
            }
        }
    }
}

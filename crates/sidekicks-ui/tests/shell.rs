// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The shell in a headless window: it shows the panel the layout names, follows layout changes,
//! and keeps the centre when the dock is folded.

use sidekicks_ui::shell::{Layout, ShellProps, default_panels};
use sidekicks_ui::theme::SidekicksThemeProps;
use zgui::prelude::*;
use zgui::view;
use zgui_testkit_view::Window;

struct Mounted {
    window: Window,
    layout: RwSignal<Layout>,
}

impl Mounted {
    fn text(&self) -> String {
        self.window.frame();
        self.window.dom.tree().text_content(self.window.root)
    }
}

fn mount(layout: Layout) -> Mounted {
    let window = Window::open();
    window.place(window.root, 0.0, 0.0, 1200.0, 800.0);
    let layout = window.scope.with(|| RwSignal::new(layout));
    let mut built = window.scope.with(|| {
        view! {
            SidekicksTheme {
                Shell(
                    registry = default_panels(),
                    layout = layout,
                    status = "config.yaml".to_owned(),
                ) {
                    text {"The centre"}
                }
            }
        }
        .into_view()
        .build(&mut window.cx.cx())
    });
    built.mount(&window.dom_handle, window.root, None);
    core::mem::forget(built);
    Mounted { window, layout }
}

#[test]
fn the_shell_shows_the_saved_panel_the_centre_and_the_status() {
    let shell = mount(Layout {
        panel: "agents".into(),
        ..Layout::default()
    });
    let text = shell.text();
    assert!(text.contains("Agents"), "{text:?}");
    assert!(text.contains("agents of this configuration"), "{text:?}");
    assert!(text.contains("The centre"), "{text:?}");
    assert!(text.contains("config.yaml"), "{text:?}");
}

#[test]
fn choosing_another_panel_shows_it() {
    let shell = mount(Layout::default());
    assert!(shell.text().contains("channels of this configuration"));
    shell.layout.update(|layout| layout.panel = "logs".into());
    let text = shell.text();
    assert!(text.contains("standard error"), "{text:?}");
    assert!(!text.contains("channels of this configuration"), "{text:?}");
}

#[test]
fn folding_the_dock_hides_the_panel_and_keeps_the_centre() {
    let shell = mount(Layout::default());
    shell.layout.update(|layout| layout.collapsed = true);
    let text = shell.text();
    assert!(!text.contains("channels of this configuration"), "{text:?}");
    assert!(text.contains("The centre"), "{text:?}");
    shell.layout.update(|layout| layout.collapsed = false);
    assert!(shell.text().contains("channels of this configuration"));
}

#[test]
fn a_saved_panel_that_no_longer_exists_shows_the_first_one() {
    let shell = mount(Layout {
        panel: "removed".into(),
        ..Layout::default()
    });
    assert!(shell.text().contains("channels of this configuration"));
}

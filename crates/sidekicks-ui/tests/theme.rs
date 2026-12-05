// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! `SidekicksTheme` in a headless window: it mounts its children and installs Sidekicks' tokens.

use sidekicks_ui::theme::{SidekicksThemeProps, ThemeChoice};
use zgui::prelude::*;
use zgui::view;
use zgui_testkit_view::Window;
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;

thread_local! {
    /// The dark background of the theme in force where `ReadTheme` was mounted.
    static SEEN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// Records the dark background of the theme in force where it is mounted.
#[component]
fn ReadTheme() -> impl IntoView {
    let background = use_theme().map(|theme| theme.themes().get().dark.color.background.clone());
    SEEN.with(|seen| *seen.borrow_mut() = background);
    view! { text {""} }
}

#[test]
fn the_theme_mounts_its_children_with_sidekicks_tokens() {
    let window = Window::open();
    window.place(window.root, 0.0, 0.0, 800.0, 600.0);
    let mut built = window.scope.with(|| {
        view! {
            SidekicksTheme(scheme = ThemeChoice::Dark.scheme()) {
                Button {"Save"}
                ReadTheme()
            }
        }
        .into_view()
        .build(&mut window.cx.cx())
    });
    built.mount(&window.dom_handle, window.root, None);
    core::mem::forget(built);
    window.frame();

    let text = window.dom.tree().text_content(window.root);
    assert!(text.contains("Save"), "{text:?}");
    assert_eq!(
        SEEN.with(|seen| seen.borrow().clone()).as_deref(),
        Some("#18191d")
    );
}

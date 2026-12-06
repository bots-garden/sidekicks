// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The shell driven like a person would: clicking the dock's buttons (the example for the view
//! families that follow, issue #29).

mod support;

use sidekicks_ui::shell::{Layout, ShellProps, default_panels};
use sidekicks_ui::theme::SidekicksThemeProps;
use support::Harness;
use zgui::prelude::*;
use zgui::view;

fn shell(layout: RwSignal<Layout>) -> impl IntoView {
    view! {
        SidekicksTheme {
            Shell(registry = default_panels(), layout = layout, status = "config.yaml".to_owned()) {
                text {"The centre"}
            }
        }
    }
}

fn mounted() -> (Harness, RwSignal<Layout>) {
    let mut layout = None;
    let harness = Harness::mount(|| {
        let signal = RwSignal::new(Layout::default());
        layout = Some(signal);
        shell(signal)
    });
    (harness, layout.expect("mounted"))
}

#[test]
fn each_dock_button_is_named_after_its_panel() {
    let (harness, _layout) = mounted();
    for title in [
        "Channels",
        "Agents",
        "Settings",
        "Logs",
        "Fold or unfold the dock",
    ] {
        assert!(
            harness.by_label(title).is_some(),
            "no button named {title:?}"
        );
    }
}

#[test]
fn clicking_a_dock_button_shows_its_panel_and_saves_the_choice() {
    let (harness, layout) = mounted();
    assert!(harness.click_label("Logs"), "the click reached no handler");
    assert!(
        harness.text().contains("standard error"),
        "{}",
        harness.text()
    );
    assert_eq!(layout.get_untracked().panel, "logs");
}

#[test]
fn the_fold_button_folds_and_unfolds_the_dock() {
    let (harness, layout) = mounted();
    harness.click_label("Fold or unfold the dock");
    assert!(layout.get_untracked().collapsed);
    assert!(!harness.text().contains("channels of this configuration"));
    harness.click_label("Fold or unfold the dock");
    assert!(!layout.get_untracked().collapsed);
    assert!(harness.text().contains("channels of this configuration"));
}

#[test]
fn the_status_line_is_announced_as_a_status() {
    let (harness, _layout) = mounted();
    assert_eq!(harness.by_role(zgui::vocab::Role::Status).len(), 1);
}

#[test]
fn enter_on_the_fold_button_folds_the_dock() {
    let (harness, layout) = mounted();
    let fold = harness
        .by_label("Fold or unfold the dock")
        .expect("the fold button");
    harness.press(fold, NamedKey::Enter);
    assert!(layout.get_untracked().collapsed);
}

#[test]
fn switching_the_language_changes_the_texts_without_remounting() {
    use sidekicks_ui::i18n::{Language, provide_language};
    let mut language = None;
    let harness = Harness::mount(|| {
        let chosen = RwSignal::new(Language::English);
        provide_language(chosen);
        language = Some(chosen);
        shell(RwSignal::new(Layout::default()))
    });
    let language = language.expect("mounted");
    assert!(harness.text().contains("Channels"));
    assert!(harness.by_label("Logs").is_some());

    language.set(Language::French);
    let text = harness.text();
    assert!(text.contains("Canaux"), "{text}");
    assert!(text.contains("Les canaux de cette configuration"), "{text}");
    assert!(
        harness.by_label("Journaux").is_some(),
        "dock button names follow the language"
    );
    assert!(harness.by_label("Replier ou déplier le dock").is_some());
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The tokens of both themes, checked the way the Go version's `contrast.test.ts` did, but on the
//! zgui-ui theme values themselves.

use super::*;

fn ratio(text: &str, background: &str) -> f64 {
    contrast_ratio(text, background).unwrap_or_else(|| panic!("{text} or {background}"))
}

fn themes() -> [(&'static str, Theme); 2] {
    [("light", light()), ("dark", dark())]
}

#[test]
fn every_declaration_names_a_zgui_token() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let mut theme = Theme::light();
        for (property, value) in declarations(scheme) {
            assert!(
                theme.set(property, value),
                "{property} is not a zgui-ui token"
            );
        }
    }
}

#[test]
fn text_colours_reach_aa_on_every_surface() {
    for (name, theme) in themes() {
        let color = &theme.color;
        let texts = [
            ("foreground", &color.foreground),
            ("muted-foreground", &color.muted_foreground),
            ("primary", &color.primary),
            ("destructive", &color.destructive),
            ("success", &color.success),
            ("warning", &color.warning),
        ];
        let surfaces = [
            ("background", &color.background),
            ("card", &color.card),
            ("muted", &color.muted),
        ];
        let mut failures = Vec::new();
        for (text_name, text) in texts {
            for (surface_name, surface) in surfaces {
                let found = ratio(text, surface);
                if found < AA_TEXT {
                    failures.push(format!(
                        "{name}: {text_name} on {surface_name} = {found:.2}"
                    ));
                }
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }
}

#[test]
fn text_on_filled_controls_reaches_aa() {
    for (name, theme) in themes() {
        let color = &theme.color;
        for (fill, text) in [
            (&color.primary, &color.primary_foreground),
            (&color.destructive, &color.destructive_foreground),
            (&color.success, &color.success_foreground),
            (&color.warning, &color.warning_foreground),
            (&color.secondary, &color.secondary_foreground),
            (&color.accent, &color.accent_foreground),
        ] {
            let found = ratio(text, fill);
            assert!(found >= AA_TEXT, "{name}: {text} on {fill} = {found:.2}");
        }
    }
}

#[test]
fn the_focus_ring_stands_out_from_every_surface() {
    for (name, theme) in themes() {
        let color = &theme.color;
        for surface in [&color.background, &color.card, &color.muted] {
            let found = ratio(&color.ring, surface);
            assert!(
                found >= AA_NON_TEXT,
                "{name}: ring on {surface} = {found:.2}"
            );
        }
    }
}

#[test]
fn the_radius_and_the_framework_spacing_and_motion_are_in_force() {
    for (_, theme) in themes() {
        assert_eq!(theme.radius.base, RADIUS_BASE);
    }
    assert_eq!(light().space, Theme::light().space);
    assert_eq!(light().motion, Theme::light().motion);
}

#[test]
fn the_config_value_picks_the_scheme() {
    assert_eq!(
        ThemeChoice::from_config("light").scheme(),
        ColorScheme::Light
    );
    assert_eq!(ThemeChoice::from_config("dark").scheme(), ColorScheme::Dark);
    assert_eq!(
        ThemeChoice::from_config("system").scheme(),
        ColorScheme::System
    );
    assert_eq!(ThemeChoice::from_config("").scheme(), ColorScheme::System);
}

#[test]
fn letter_avatars_are_readable_in_both_schemes() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let letter = Palette::SIDEKICKS.on_accent.get(scheme);
        for circle in Palette::AVATARS {
            let found = ratio(letter, circle.get(scheme));
            assert!(
                found >= AA_TEXT,
                "{scheme:?}: {letter} on {circle:?} = {found:.2}"
            );
        }
    }
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The look of Sidekicks: its palette mapped onto the zgui-ui tokens, the light/dark/system
//! choice of `ui.theme`, and the contrast rules the tokens must meet.
//!
//! Spacing, typography, shadows and motion keep the zgui-ui values; the colours and the corner
//! radius are Sidekicks' own (the Go version's palette, `--radius: 8px`).

mod contrast;
mod palette;
mod provider;

pub use contrast::{AA_NON_TEXT, AA_TEXT, contrast_ratio, luminance};
pub use palette::{LogoColors, Pair, Palette, Scheme};
pub use provider::{SidekicksTheme, SidekicksThemeProps};

use zgui_ui_tokens::{ColorScheme, Theme};

/// The corner radius every other radius token derives from.
pub const RADIUS_BASE: &str = "8px";

/// The value of `ui.theme` in the configuration.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeChoice {
    /// Follow the desktop's appearance (on macOS, read when the window opens: ADR 0002).
    #[default]
    System,
    /// Always light.
    Light,
    /// Always dark.
    Dark,
}

impl ThemeChoice {
    /// Reads `ui.theme`: `light` and `dark` force a scheme, anything else follows the desktop,
    /// as in the Go version.
    ///
    /// ```
    /// use sidekicks_ui::theme::ThemeChoice;
    ///
    /// assert_eq!(ThemeChoice::from_config("dark"), ThemeChoice::Dark);
    /// assert_eq!(ThemeChoice::from_config("purple"), ThemeChoice::System);
    /// ```
    #[must_use]
    pub fn from_config(value: &str) -> Self {
        match value {
            "light" => ThemeChoice::Light,
            "dark" => ThemeChoice::Dark,
            _ => ThemeChoice::System,
        }
    }

    /// The zgui scheme this choice presents in.
    #[must_use]
    pub fn scheme(self) -> ColorScheme {
        match self {
            ThemeChoice::System => ColorScheme::System,
            ThemeChoice::Light => ColorScheme::Light,
            ThemeChoice::Dark => ColorScheme::Dark,
        }
    }
}

/// The zgui-ui custom properties Sidekicks sets in `scheme`, as `(property, value)`.
///
/// ```
/// use sidekicks_ui::theme::{declarations, Scheme};
///
/// assert!(declarations(Scheme::Dark).contains(&("--zui-color-ring", "#7aa2f7")));
/// ```
#[must_use]
pub fn declarations(scheme: Scheme) -> Vec<(&'static str, &'static str)> {
    let p = Palette::SIDEKICKS;
    let colours = vec![
        ("--zui-color-background", p.background),
        ("--zui-color-foreground", p.text),
        ("--zui-color-card", p.panel),
        ("--zui-color-card-foreground", p.text),
        ("--zui-color-popover", p.panel),
        ("--zui-color-popover-foreground", p.text),
        ("--zui-color-primary", p.accent),
        ("--zui-color-primary-foreground", p.on_accent),
        ("--zui-color-secondary", p.panel_2),
        ("--zui-color-secondary-foreground", p.text),
        ("--zui-color-muted", p.panel_2),
        ("--zui-color-muted-foreground", p.muted),
        ("--zui-color-accent", p.panel_2),
        ("--zui-color-accent-foreground", p.text),
        ("--zui-color-destructive", p.danger),
        ("--zui-color-destructive-foreground", p.on_tone),
        ("--zui-color-danger", p.danger),
        ("--zui-color-success", p.ok),
        ("--zui-color-success-foreground", p.on_tone),
        ("--zui-color-warning", p.warn),
        ("--zui-color-warning-foreground", p.on_tone),
        ("--zui-color-border", p.border),
        ("--zui-color-input", p.divider),
        ("--zui-color-ring", p.accent),
        ("--zui-color-sidebar", p.panel),
        ("--zui-color-sidebar-foreground", p.text),
        ("--zui-color-sidebar-primary", p.accent),
        ("--zui-color-sidebar-primary-foreground", p.on_accent),
        ("--zui-color-sidebar-accent", p.panel_2),
        ("--zui-color-sidebar-accent-foreground", p.text),
        ("--zui-color-sidebar-border", p.divider),
        ("--zui-color-sidebar-ring", p.accent),
    ];
    let avatars = [
        "--zui-color-chart-1",
        "--zui-color-chart-2",
        "--zui-color-chart-3",
        "--zui-color-chart-4",
        "--zui-color-chart-5",
    ]
    .into_iter()
    .zip(Palette::AVATARS);
    let mut declarations: Vec<_> = colours
        .into_iter()
        .chain(avatars)
        .map(|(property, colour): (&'static str, Pair)| (property, colour.get(scheme)))
        .collect();
    declarations.push(("--zui-radius-base", RADIUS_BASE));
    declarations
}

/// A zgui-ui theme (`base`, the framework's light or dark set) with Sidekicks' tokens over it.
fn themed(mut base: Theme, scheme: Scheme) -> Theme {
    for (property, value) in declarations(scheme) {
        base.set(property, value);
    }
    base
}

/// Sidekicks' light theme.
///
/// ```
/// let theme = sidekicks_ui::theme::light();
/// assert_eq!(theme.color.background, "#f6f6f7");
/// ```
#[must_use]
pub fn light() -> Theme {
    themed(Theme::light(), Scheme::Light)
}

/// Sidekicks' dark theme.
///
/// ```
/// let theme = sidekicks_ui::theme::dark();
/// assert_eq!(theme.color.background, "#18191d");
/// ```
#[must_use]
pub fn dark() -> Theme {
    themed(Theme::dark(), Scheme::Dark)
}

#[cfg(test)]
mod tests;

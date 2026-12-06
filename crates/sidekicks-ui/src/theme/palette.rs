// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The colours of Sidekicks, the same as the Go version's (`frontend/src/style.css`): one table,
//! each colour with its light and dark value side by side.

/// Light or dark: which value of a [`Pair`] is in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    /// On a light surface.
    Light,
    /// On a dark surface.
    Dark,
}

/// One colour, as `#rrggbb`, in both schemes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pair {
    /// The value on a light surface.
    pub light: &'static str,
    /// The value on a dark surface.
    pub dark: &'static str,
}

impl Pair {
    /// The value in `scheme`.
    ///
    /// ```
    /// use sidekicks_ui::theme::{Palette, Scheme};
    ///
    /// assert_eq!(Palette::SIDEKICKS.text.get(Scheme::Dark), "#e6e7eb");
    /// ```
    #[must_use]
    pub const fn get(self, scheme: Scheme) -> &'static str {
        match scheme {
            Scheme::Light => self.light,
            Scheme::Dark => self.dark,
        }
    }
}

const fn pair(light: &'static str, dark: &'static str) -> Pair {
    Pair { light, dark }
}

/// The colours of the interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// The window behind the panels.
    pub background: Pair,
    /// A panel.
    pub panel: Pair,
    /// A raised surface inside a panel: hovered rows, inputs.
    pub panel_2: Pair,
    /// The border of controls and cards.
    pub border: Pair,
    /// The line between two panels, a little stronger than `border` (as in Zed).
    pub divider: Pair,
    /// Body text.
    pub text: Pair,
    /// Secondary text.
    pub muted: Pair,
    /// Links, the primary action and the focus ring.
    pub accent: Pair,
    /// Text drawn on `accent` (primary buttons).
    pub on_accent: Pair,
    /// Errors and destructive actions.
    pub danger: Pair,
    /// Success.
    pub ok: Pair,
    /// Warnings.
    pub warn: Pair,
    /// Text drawn on `danger`, `ok` and `warn` fills.
    pub on_tone: Pair,
    /// The background of code.
    pub code_background: Pair,
}

impl Palette {
    /// Sidekicks' palette.
    pub const SIDEKICKS: Palette = Palette {
        background: pair("#f6f6f7", "#18191d"),
        panel: pair("#ffffff", "#1f2025"),
        panel_2: pair("#f0f1f3", "#26282e"),
        border: pair("#e2e3e6", "#2f3138"),
        divider: pair("#c8cad0", "#464a53"),
        text: pair("#1d1f24", "#e6e7eb"),
        muted: pair("#686c77", "#8b8f9a"),
        accent: pair("#3667d0", "#7aa2f7"),
        on_accent: pair("#ffffff", "#18191d"),
        danger: pair("#c9354f", "#f7768e"),
        ok: pair("#317b3f", "#9ece6a"),
        warn: pair("#906313", "#e0af68"),
        on_tone: pair("#ffffff", "#18191d"),
        code_background: pair("#f4f5f7", "#15161a"),
    };
}

impl Palette {
    /// The circles of the agents' letter avatars (`--zui-color-chart-1` to `-5`), under text in
    /// `on_accent`: the Go version's first five avatar colours in the light scheme, lighter ones
    /// under dark text in the dark scheme.
    pub const AVATARS: [Pair; 5] = [
        pair("#3667d0", "#7aa2f7"),
        pair("#c9354f", "#f7768e"),
        pair("#317b3f", "#9ece6a"),
        pair("#8a4fb5", "#bb9af7"),
        pair("#b2541a", "#ff9e64"),
    ];
}

/// The colours of the Orbite logo: you in the centre, your agents in orbit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogoColors {
    /// The orbit.
    pub ring: Pair,
    /// The centre.
    pub centre: Pair,
    /// The first agent.
    pub teal: Pair,
    /// The second agent.
    pub coral: Pair,
}

impl LogoColors {
    /// The logo's colours (Go `docs/design/README.md`, Logo).
    pub const ORBITE: LogoColors = LogoColors {
        ring: pair("#c9cce8", "#4a5078"),
        centre: pair("#1e2240", "#ffffff"),
        teal: pair("#12a39a", "#2fd1c5"),
        coral: pair("#ff7a59", "#ff7a59"),
    };
}

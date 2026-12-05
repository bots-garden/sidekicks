// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`SidekicksTheme`]: the zgui-ui `ThemeProvider` with Sidekicks' two themes.

use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui_ui_tokens::prelude::*;

/// Gives everything inside it Sidekicks' tokens, in the scheme `scheme` asks for.
///
/// `scheme` is a signal so that a change of `ui.theme` re-declares the tokens with nothing
/// remounted. Elements that draw text themselves (the editor, the terminal) must still take
/// their `color` and `background` from the tokens (ADR 0002, decision 7).
///
/// ```no_run
/// use sidekicks_ui::theme::{SidekicksTheme, SidekicksThemeProps, ThemeChoice};
/// use zgui::prelude::*;
///
/// let ui = view! {
///     SidekicksTheme(scheme = ThemeChoice::Dark.scheme()) { text {"Hello"} }
/// };
/// ```
#[component]
#[must_use]
pub fn SidekicksTheme(
    /// Which scheme to present in; follows the desktop when left out.
    #[prop(into, default = Signal::stored_local(ColorScheme::System))]
    scheme: Signal<ColorScheme, LocalStorage>,
    /// What the tokens apply to.
    children: Children,
) -> impl IntoView {
    view! {
        ThemeProvider(light = super::light(), dark = super::dark(), scheme = scheme) {
            {children.into_view_once()}
        }
    }
}

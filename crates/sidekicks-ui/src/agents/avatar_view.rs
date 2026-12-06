// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Draws an [`Avatar`]. Decorative: the agent's title is always written next to it, so it is
//! hidden from screen readers.

use zgui::prelude::*;
use zgui::vocab::PropValue;

use super::avatar::Avatar;

/// The avatar of the agent `name` (`icon` and `title` as the configuration writes them): a logo
/// on a disc, an emoji, or a letter in a coloured circle (`--zui-color-chart-<n>`).
pub(super) fn avatar_view(icon: Option<&str>, title: &str, name: &str) -> AnyView {
    match Avatar::of(icon, title, name) {
        Avatar::Logo(logo) => AnyView::new(view! {
            box(class = "sk-avatar sk-avatar-logo", attr:data-logo = logo.name, a11y:hidden = true) {
                vector(
                    class = "sk-avatar-mark",
                    prop:d = PropValue::from(logo.path),
                    prop:viewBox = PropValue::from("0 0 24 24"),
                )
            }
        }),
        Avatar::Emoji(emoji) => AnyView::new(view! {
            text(class = "sk-avatar-emoji", a11y:hidden = true) {{emoji.to_string()}}
        }),
        Avatar::Letter { letter, colour } => AnyView::new(view! {
            box(class = format!("sk-avatar sk-avatar-letter sk-avatar-{colour}"), a11y:hidden = true) {
                text {{letter.to_string()}}
            }
        }),
    }
}

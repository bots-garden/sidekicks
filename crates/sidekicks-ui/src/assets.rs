// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The logo ("Orbite": you in the centre, your agents in orbit) and the application icon, as
//! SVG text. The raster icons for the packagers (`appicon.png` 1024 px, `icons.icns`,
//! `icon.ico`) are files in `crates/sidekicks-ui/assets/icons/`.

/// The mark on a light ground.
pub const MARK: &str = include_str!("../assets/logo/sidekicks-mark.svg");

/// The mark on a dark ground.
pub const MARK_DARK: &str = include_str!("../assets/logo/sidekicks-mark-dark.svg");

/// The mark at 16-32 px: without the orbit, which no longer reads at that size.
pub const FAVICON: &str = include_str!("../assets/logo/sidekicks-favicon.svg");

/// The application icon (the source of `appicon.png`, `icons.icns` and `icon.ico`).
pub const APP_ICON: &str = include_str!("../assets/icons/appicon.svg");

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::{LogoColors, Scheme};

    #[test]
    fn every_svg_is_an_svg_document() {
        for svg in [MARK, MARK_DARK, FAVICON, APP_ICON] {
            assert!(svg.contains("<svg") && svg.trim_end().ends_with("</svg>"));
        }
    }

    #[test]
    fn each_mark_uses_the_logo_colours_of_its_ground() {
        let logo = LogoColors::ORBITE;
        let uses = |svg: &str, scheme: Scheme| {
            [logo.centre, logo.teal, logo.coral]
                .iter()
                .all(|colour| svg.to_lowercase().contains(colour.get(scheme)))
        };
        assert!(uses(MARK, Scheme::Light));
        assert!(uses(MARK_DARK, Scheme::Dark));
    }
}

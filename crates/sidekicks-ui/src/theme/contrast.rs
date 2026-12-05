// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! WCAG contrast: the colours of the theme must stay readable. Level AA asks 4.5:1 for text and
//! 3:1 for large text and parts of controls (a focus ring).

/// The minimum contrast of body text (WCAG AA).
pub const AA_TEXT: f64 = 4.5;

/// The minimum contrast of a control's parts, such as a focus ring (WCAG AA).
pub const AA_NON_TEXT: f64 = 3.0;

/// The relative luminance of a `#rrggbb` colour, from 0 (black) to 1 (white); `None` when the
/// text is not a `#rrggbb` colour.
///
/// ```
/// use sidekicks_ui::theme::luminance;
///
/// assert_eq!(luminance("#ffffff"), Some(1.0));
/// assert_eq!(luminance("red"), None);
/// ```
#[must_use]
pub fn luminance(hex: &str) -> Option<f64> {
    let digits = hex.strip_prefix('#').filter(|digits| digits.len() == 6)?;
    let channel = |start: usize| -> Option<f64> {
        let value = f64::from(u8::from_str_radix(digits.get(start..start + 2)?, 16).ok()?) / 255.0;
        Some(if value <= 0.039_28 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        })
    };
    Some(0.2126 * channel(0)? + 0.7152 * channel(2)? + 0.0722 * channel(4)?)
}

/// The contrast ratio of two `#rrggbb` colours, from 1 to 21, whatever their order.
///
/// ```
/// use sidekicks_ui::theme::contrast_ratio;
///
/// assert_eq!(contrast_ratio("#000000", "#ffffff").map(f64::round), Some(21.0));
/// ```
#[must_use]
pub fn contrast_ratio(first: &str, second: &str) -> Option<f64> {
    let (first, second) = (luminance(first)?, luminance(second)?);
    let (light, dark) = if first >= second {
        (first, second)
    } else {
        (second, first)
    };
    Some((light + 0.05) / (dark + 0.05))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_colour_has_no_contrast() {
        assert_eq!(contrast_ratio("#3667d0", "#3667d0"), Some(1.0));
    }

    #[test]
    fn the_order_does_not_matter() {
        assert_eq!(
            contrast_ratio("#1d1f24", "#f6f6f7"),
            contrast_ratio("#f6f6f7", "#1d1f24")
        );
    }

    #[test]
    fn a_text_that_is_not_a_hex_colour_has_no_luminance() {
        for text in ["", "#fff", "#gggggg", "oklch(1 0 0)", "#1234567"] {
            assert_eq!(luminance(text), None, "{text}");
        }
    }

    #[test]
    fn mid_grey_is_between_the_bounds() {
        let ratio = contrast_ratio("#777777", "#ffffff").unwrap();
        assert!(ratio > 4.4 && ratio < 4.5, "{ratio}");
    }
}

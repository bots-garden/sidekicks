// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! An agent's avatar: the logo of its brand (`icon: logo:<name>`), its emoji, or a letter in a
//! coloured circle when its icon is neither (a letter, an unknown logo, or nothing). Go reference:
//! `frontend/src/lib/avatar.ts`.

use super::logos::{Logo, logo};

/// How many colours letter avatars take from: the theme's `--zui-color-chart-1` to `-5`.
pub const AVATAR_COLOURS: u32 = 5;

/// What an agent's avatar shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Avatar {
    /// The logo of its brand.
    Logo(&'static Logo),
    /// Its emoji, as written.
    Emoji(char),
    /// A letter in a circle of the colour `colour` (from 1 to [`AVATAR_COLOURS`]), the same
    /// for an agent from one launch to the next.
    Letter {
        /// The letter, uppercased.
        letter: char,
        /// Which `--zui-color-chart-<colour>` fills the circle.
        colour: u32,
    },
}

impl Avatar {
    /// The avatar of an agent: its logo or its emoji, otherwise the letter of its icon, or the
    /// first letter of its title (then of its name), in a circle of a colour picked from its
    /// name.
    ///
    /// ```
    /// use sidekicks_ui::agents::Avatar;
    ///
    /// assert_eq!(Avatar::of(Some("🐮"), "Garfield", "garfield"), Avatar::Emoji('🐮'));
    /// assert!(matches!(Avatar::of(Some("logo:claude"), "Claude", "claude"), Avatar::Logo(_)));
    /// assert!(matches!(Avatar::of(None, "Hélène", "helene"), Avatar::Letter { letter: 'H', .. }));
    /// assert!(matches!(Avatar::of(Some("m"), "Milo", "milo"), Avatar::Letter { letter: 'M', .. }));
    /// ```
    #[must_use]
    pub fn of(icon: Option<&str>, title: &str, name: &str) -> Self {
        let icon = icon.map_or("", str::trim);
        if let Some(found) = icon.strip_prefix("logo:").and_then(logo) {
            return Avatar::Logo(found);
        }
        let first = icon.chars().next();
        if let Some(emoji) = first.filter(|first| is_emoji(*first)) {
            return Avatar::Emoji(emoji);
        }
        let from_icon = if icon.starts_with("logo:") {
            None
        } else {
            initial(icon)
        };
        let letter = from_icon
            .or_else(|| initial(title))
            .or_else(|| initial(name))
            .unwrap_or('?');
        Avatar::Letter {
            letter,
            colour: colour_of(name),
        }
    }
}

/// Whether `character` is an emoji (pictographs, symbols, dingbats, flags), shown as it is.
fn is_emoji(character: char) -> bool {
    matches!(u32::from(character),
        0x2300..=0x23FF | 0x2600..=0x27BF | 0x2B00..=0x2BFF | 0x1F000..=0x1FAFF)
}

/// The first letter or digit of `text`, uppercased and without its accent.
fn initial(text: &str) -> Option<char> {
    let first = text.chars().find(|character| character.is_alphanumeric())?;
    let upper = first.to_uppercase().next().unwrap_or(first);
    Some(without_accent(upper))
}

/// The base letter of an accented capital of the Latin alphabets of Western Europe.
fn without_accent(letter: char) -> char {
    match letter {
        'À'..='Å' => 'A',
        'Ç' => 'C',
        'È'..='Ë' => 'E',
        'Ì'..='Ï' => 'I',
        'Ñ' => 'N',
        'Ò'..='Ö' | 'Ø' => 'O',
        'Ù'..='Ü' => 'U',
        'Ý' | 'Ÿ' => 'Y',
        other => other,
    }
}

/// A colour that stays the same for an agent, from its name.
fn colour_of(name: &str) -> u32 {
    let hash = name.chars().fold(0_u32, |hash, character| {
        hash.wrapping_mul(31).wrapping_add(u32::from(character))
    });
    hash % AVATAR_COLOURS + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn letter(avatar: Avatar) -> char {
        match avatar {
            Avatar::Letter { letter, .. } => letter,
            other => panic!("not a letter: {other:?}"),
        }
    }

    #[test]
    fn a_known_logo_is_drawn() {
        let Avatar::Logo(found) = Avatar::of(Some(" logo:mistral "), "Le Chat", "chat") else {
            panic!("a logo");
        };
        assert_eq!(found.title, "Mistral AI");
    }

    #[test]
    fn an_unknown_logo_gives_the_letter_of_the_title() {
        assert_eq!(letter(Avatar::of(Some("logo:acme"), "Zed", "zed")), 'Z');
    }

    #[test]
    fn emojis_symbols_and_flags_are_shown_as_they_are() {
        for (icon, emoji) in [("🤖", '🤖'), ("⚙️", '⚙'), ("☕", '☕'), ("🇫🇷", '🇫')]
        {
            assert_eq!(
                Avatar::of(Some(icon), "x", "x"),
                Avatar::Emoji(emoji),
                "{icon}"
            );
        }
    }

    #[test]
    fn the_letter_comes_from_the_icon_then_the_title_then_the_name() {
        assert_eq!(letter(Avatar::of(Some("k"), "Milo", "milo")), 'K');
        assert_eq!(letter(Avatar::of(None, "  émile", "x")), 'E');
        assert_eq!(letter(Avatar::of(Some(""), "", "bob")), 'B');
        assert_eq!(letter(Avatar::of(None, "…", "—")), '?');
    }

    #[test]
    fn the_colour_depends_on_the_name_only_and_stays_in_range() {
        let colour = |avatar| match avatar {
            Avatar::Letter { colour, .. } => colour,
            other => panic!("not a letter: {other:?}"),
        };
        assert_eq!(
            colour(Avatar::of(None, "Alice", "alice")),
            colour(Avatar::of(Some("Q"), "Other", "alice"))
        );
        for name in ["a", "bob", "claude", "zed", "", "Hélène"] {
            assert!((1..=AVATAR_COLOURS).contains(&colour(Avatar::of(None, "x", name))));
        }
    }
}

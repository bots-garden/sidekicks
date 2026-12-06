// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The language of the interface (ADR 0011): English by default, French with
//! `ui: language: fr`, switched live.
//!
//! Every text is a [`Text`] key with its English and French texts. A view shows one with
//! [`tr`] (or the [`t!`](crate::t) macro), which follows the language provided by
//! [`provide_language`]: changing that signal changes every text on screen, with nothing
//! remounted. Agent titles and channel names are the person's data and are never translated.

mod texts;

pub use texts::Text;

use zgui::prelude::*;
use zgui::reactive::{provide_context, use_context};

/// A language of the interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Language {
    /// English, the default.
    #[default]
    English,
    /// French.
    French,
}

impl Language {
    /// Reads `ui.language` of the configuration: `fr` is French, anything else English.
    ///
    /// ```
    /// use sidekicks_ui::i18n::Language;
    ///
    /// assert_eq!(Language::from_code("fr"), Language::French);
    /// assert_eq!(Language::from_code("de"), Language::English);
    /// ```
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        if code == "fr" {
            Language::French
        } else {
            Language::English
        }
    }
}

impl Text {
    /// The text in `language`, each `{name}` replaced by the value given for `name`.
    ///
    /// ```
    /// use sidekicks_ui::i18n::{Language, Text};
    ///
    /// let status = Text::StatusConfig.render(Language::French, &[("file", "config.yaml")]);
    /// assert_eq!(status, "Configuration : config.yaml");
    /// ```
    #[must_use]
    pub fn render(self, language: Language, values: &[(&str, &str)]) -> String {
        let mut text = self.template(language).to_owned();
        for (name, value) in values {
            text = text.replace(&format!("{{{name}}}"), value);
        }
        text
    }
}

/// The language every view below follows, provided once by the application.
#[derive(Clone, Copy)]
struct LanguageContext(RwSignal<Language>);

/// Makes `language` the language of the views built in the current scope and below.
pub fn provide_language(language: RwSignal<Language>) {
    provide_context(LanguageContext(language));
}

/// The language in force in the current scope (English when none was provided).
#[must_use]
pub fn current_language() -> Language {
    use_context::<LanguageContext>().map_or(Language::English, |context| context.0.get())
}

/// The language in force, as a closure to call inside a reactive closure of a view: the view
/// then follows a change of language (English when none was provided).
///
/// ```no_run
/// use sidekicks_ui::i18n::{language, Text};
/// use zgui::prelude::*;
///
/// let in_force = language();
/// let ending = view! { text {{move || Text::Welcome.render(in_force(), &[])}} };
/// ```
pub fn language() -> impl Fn() -> Language + Clone + 'static {
    let language = use_context::<LanguageContext>();
    move || language.map_or(Language::English, |context| context.0.get())
}

/// A text that follows the language: a closure to put in a view, re-run when the language
/// changes.
///
/// ```no_run
/// use sidekicks_ui::i18n::{tr, Text};
/// use zgui::prelude::*;
///
/// let title = view! { text {{tr(Text::PanelLogs)}} };
/// ```
pub fn tr(text: Text) -> impl Fn() -> String + Clone + 'static {
    let language = use_context::<LanguageContext>();
    move || {
        text.template(language.map_or(Language::English, |context| context.0.get()))
            .to_owned()
    }
}

/// The same with `{variables}`, whose values are given as `(name, value)` pairs.
pub fn tr_with(
    text: Text,
    values: Vec<(&'static str, String)>,
) -> impl Fn() -> String + Clone + 'static {
    let language = use_context::<LanguageContext>();
    move || {
        let pairs: Vec<(&str, &str)> = values
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        text.render(
            language.map_or(Language::English, |context| context.0.get()),
            &pairs,
        )
    }
}

/// `t!(Key)` is [`tr`]`(Text::Key)`; `t!(Key, name = value, …)` is [`tr_with`].
///
/// ```no_run
/// use sidekicks_ui::t;
///
/// let status = t!(StatusConfig, file = "config.yaml".to_owned());
/// ```
#[macro_export]
macro_rules! t {
    ($key:ident) => {
        $crate::i18n::tr($crate::i18n::Text::$key)
    };
    ($key:ident, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::i18n::tr_with(
            $crate::i18n::Text::$key,
            vec![$((stringify!($name), $value.to_string())),+],
        )
    };
}

/// The `{variables}` of a template, for the tests of the texts.
#[cfg(test)]
pub(crate) fn variables(template: &str) -> std::collections::BTreeSet<&str> {
    template
        .split('{')
        .skip(1)
        .filter_map(|rest| rest.split_once('}').map(|(name, _)| name))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_use_the_same_variables() {
        for text in Text::ALL {
            assert_eq!(
                variables(text.template(Language::English)),
                variables(text.template(Language::French)),
                "{text:?}"
            );
        }
    }

    #[test]
    fn no_text_is_empty() {
        for text in Text::ALL {
            for language in [Language::English, Language::French] {
                assert!(
                    !text.template(language).trim().is_empty(),
                    "{text:?} in {language:?}"
                );
            }
        }
    }

    #[test]
    fn rendering_fills_every_variable() {
        let status = Text::StatusConfig.render(Language::English, &[("file", "a.yaml")]);
        assert_eq!(status, "Configuration: a.yaml");
    }

    #[test]
    fn a_text_without_a_provided_language_is_english() {
        assert_eq!(current_language(), Language::English);
    }
}

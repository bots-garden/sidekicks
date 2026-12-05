// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The messages about a configuration file, in English and French (ADR 0011).
//!
//! One template per message and language, with named `{variables}`. English is the reference;
//! the tests check that every message has a French text with the same variables. The texts are
//! those of the Go version (`internal/config/problems.go`), plus the messages it did not need.

use crate::model::Language;
use crate::problem::ProblemKind;

/// Declares the message keys and the list of them all, so the tests see every key.
macro_rules! keys {
    ($($key:ident),* $(,)?) => {
        /// A message of the catalogue.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        enum Message { $($key),* }

        /// Every message of the catalogue.
        #[cfg(test)]
        const ALL: &[Message] = &[$(Message::$key),*];
    };
}

keys!(
    Syntax,
    UnknownKey,
    UnknownKeySuggestion,
    MissingKey,
    InvalidName,
    NotOneOf,
    UnknownVersion,
    TooSmall,
    TooLarge,
    InvalidDuration,
    WrongType,
    DuplicateItem,
    NotAllowedHere,
    NotAbsolute,
    TooLong,
    Empty,
    EmptyList,
    DuplicateAgent,
    DuplicateChannel,
    UnknownMember,
    UnsupportedRuntime,
    UnsupportedDefaultRuntime,
    CommandNotFound,
    UnknownTool,
    UnknownLogo,
    Other,
);

/// The template of `message` in `language`.
fn template(message: Message, language: Language) -> &'static str {
    match language {
        Language::En => english(message),
        Language::Fr => french(message),
    }
}

fn english(message: Message) -> &'static str {
    match message {
        Message::Syntax => "the file is not valid YAML: {detail}",
        Message::UnknownKey => "unknown key \"{key}\"",
        Message::UnknownKeySuggestion => "unknown key \"{key}\"; did you mean \"{suggestion}\"?",
        Message::MissingKey => "the key \"{key}\" is missing",
        Message::InvalidName => {
            "\"{value}\" is not a valid name: lowercase letters, digits, \"-\" or \"_\", no space, starting with a letter (e.g. \"alice\")"
        }
        Message::NotOneOf => "\"{value}\" is not a possible value; choose among: {choices}",
        Message::UnknownVersion => "unknown version {value}: only version 1 exists",
        Message::TooSmall => "{value} is too small; the minimum is {minimum}",
        Message::TooLarge => "{value} is too large; the maximum is {maximum}",
        Message::InvalidDuration => {
            "\"{value}\" is not a valid duration (e.g. 30s, 10m, 1h30m, or 0)"
        }
        Message::WrongType => "value of the wrong type: {expected} expected",
        Message::DuplicateItem => "\"{value}\" appears twice",
        Message::NotAllowedHere => "the key \"{key}\" makes no sense with this runtime type",
        Message::NotAbsolute => "\"{value}\" must be an absolute path (starting with /)",
        Message::TooLong => "text too long: {maximum} characters at most",
        Message::Empty => "the value cannot be empty",
        Message::EmptyList => "the list needs at least one item",
        Message::DuplicateAgent => {
            "there is already an agent called \"{name}\"; names must be unique"
        }
        Message::DuplicateChannel => {
            "there is already a channel called \"{name}\"; names must be unique"
        }
        Message::UnknownMember => "no agent is called \"{agent}\"",
        Message::UnsupportedRuntime => {
            "the agent \"{agent}\" runs with the runtime \"{runtime}\", which Sidekicks does not support: only agents in an sbx sandbox can start (runtime: type: sbx). Its entry is kept as written."
        }
        Message::UnsupportedDefaultRuntime => {
            "the agent \"{agent}\" has no runtime, so it would run on this computer (local), which Sidekicks does not support: only agents in an sbx sandbox can start (runtime: type: sbx). Its entry is kept as written."
        }
        Message::CommandNotFound => {
            "the command \"{command}\" of agent \"{agent}\" cannot be found; install it or fix the path"
        }
        Message::UnknownTool => "no tool is called \"{name}\"; the tools are: {tools}",
        Message::UnknownLogo => {
            "Sidekicks has no logo \"{name}\" (the agent shows a letter); the logos are: {logos}"
        }
        Message::Other => "{detail}",
    }
}

fn french(message: Message) -> &'static str {
    match message {
        Message::Syntax => "le fichier n'est pas du YAML valide : {detail}",
        Message::UnknownKey => "clé inconnue « {key} »",
        Message::UnknownKeySuggestion => {
            "clé inconnue « {key} » ; vouliez-vous dire « {suggestion} » ?"
        }
        Message::MissingKey => "il manque la clé « {key} »",
        Message::InvalidName => {
            "« {value} » n'est pas un nom valide : minuscules, chiffres, « - » ou « _ », sans espace, en commençant par une lettre (ex. « alice »)"
        }
        Message::NotOneOf => {
            "« {value} » n'est pas une valeur possible ; choisissez parmi : {choices}"
        }
        Message::UnknownVersion => "version {value} inconnue : seule la version 1 existe",
        Message::TooSmall => "{value} est trop petit ; le minimum est {minimum}",
        Message::TooLarge => "{value} est trop grand ; le maximum est {maximum}",
        Message::InvalidDuration => {
            "« {value} » n'est pas une durée valide (ex. 30s, 10m, 1h30m, ou 0)"
        }
        Message::WrongType => "valeur du mauvais type : il faut {expected}",
        Message::DuplicateItem => "« {value} » apparaît deux fois",
        Message::NotAllowedHere => "la clé « {key} » n'a pas de sens avec ce type de runtime",
        Message::NotAbsolute => "« {value} » doit être un chemin absolu (commençant par /)",
        Message::TooLong => "texte trop long : {maximum} caractères au maximum",
        Message::Empty => "la valeur ne peut pas être vide",
        Message::EmptyList => "la liste doit contenir au moins un élément",
        Message::DuplicateAgent => {
            "il y a déjà un agent nommé « {name} » ; les noms doivent être uniques"
        }
        Message::DuplicateChannel => {
            "il y a déjà un channel nommé « {name} » ; les noms doivent être uniques"
        }
        Message::UnknownMember => "aucun agent ne s'appelle « {agent} »",
        Message::UnsupportedRuntime => {
            "l'agent « {agent} » utilise le runtime « {runtime} », que Sidekicks ne prend pas en charge : seuls les agents dans une sandbox sbx peuvent démarrer (runtime: type: sbx). Son entrée est gardée telle quelle."
        }
        Message::UnsupportedDefaultRuntime => {
            "l'agent « {agent} » n'a pas de runtime, il tournerait donc sur cet ordinateur (local), ce que Sidekicks ne prend pas en charge : seuls les agents dans une sandbox sbx peuvent démarrer (runtime: type: sbx). Son entrée est gardée telle quelle."
        }
        Message::CommandNotFound => {
            "la commande « {command} » de l'agent « {agent} » est introuvable ; installez-la ou corrigez le chemin"
        }
        Message::UnknownTool => "aucun outil ne s'appelle « {name} » ; outils connus : {tools}",
        Message::UnknownLogo => {
            "Sidekicks n'a pas de logo « {name} » (l'agent montre une lettre) ; logos : {logos}"
        }
        Message::Other => "{detail}",
    }
}

/// The message of a problem of kind `kind`, in `language`.
pub(crate) fn message(kind: &ProblemKind, language: Language) -> String {
    let (key, variables) = key_and_variables(kind);
    render(template(key, language), &variables)
}

/// The message key of a kind, and the values of its variables.
fn key_and_variables(kind: &ProblemKind) -> (Message, Vec<(&'static str, String)>) {
    let text = |value: &String| value.clone();
    let list = |values: &[String]| values.join(", ");
    match kind {
        ProblemKind::Syntax { detail } => (Message::Syntax, vec![("detail", text(detail))]),
        ProblemKind::UnknownKey {
            key,
            suggestion: None,
        } => (Message::UnknownKey, vec![("key", text(key))]),
        ProblemKind::UnknownKey {
            key,
            suggestion: Some(suggestion),
        } => (
            Message::UnknownKeySuggestion,
            vec![("key", text(key)), ("suggestion", text(suggestion))],
        ),
        ProblemKind::MissingKey { key } => (Message::MissingKey, vec![("key", text(key))]),
        ProblemKind::InvalidName { value } => (Message::InvalidName, vec![("value", text(value))]),
        ProblemKind::NotOneOf { value, choices } => (
            Message::NotOneOf,
            vec![("value", text(value)), ("choices", list(choices))],
        ),
        ProblemKind::UnknownVersion { value } => {
            (Message::UnknownVersion, vec![("value", text(value))])
        }
        ProblemKind::TooSmall { value, minimum } => (
            Message::TooSmall,
            vec![("value", text(value)), ("minimum", text(minimum))],
        ),
        ProblemKind::TooLarge { value, maximum } => (
            Message::TooLarge,
            vec![("value", text(value)), ("maximum", text(maximum))],
        ),
        ProblemKind::InvalidDuration { value } => {
            (Message::InvalidDuration, vec![("value", text(value))])
        }
        ProblemKind::WrongType { expected } => {
            (Message::WrongType, vec![("expected", text(expected))])
        }
        ProblemKind::DuplicateItem { value } => {
            (Message::DuplicateItem, vec![("value", text(value))])
        }
        ProblemKind::NotAllowedHere { key } => (Message::NotAllowedHere, vec![("key", text(key))]),
        ProblemKind::NotAbsolute { value } => (Message::NotAbsolute, vec![("value", text(value))]),
        ProblemKind::TooLong { maximum } => (Message::TooLong, vec![("maximum", text(maximum))]),
        ProblemKind::Empty => (Message::Empty, vec![]),
        ProblemKind::EmptyList => (Message::EmptyList, vec![]),
        ProblemKind::DuplicateAgent { name } => {
            (Message::DuplicateAgent, vec![("name", text(name))])
        }
        ProblemKind::DuplicateChannel { name } => {
            (Message::DuplicateChannel, vec![("name", text(name))])
        }
        ProblemKind::UnknownMember { agent } => {
            (Message::UnknownMember, vec![("agent", text(agent))])
        }
        ProblemKind::UnsupportedRuntime { agent, runtime } => (
            Message::UnsupportedRuntime,
            vec![("agent", text(agent)), ("runtime", text(runtime))],
        ),
        ProblemKind::UnsupportedDefaultRuntime { agent } => (
            Message::UnsupportedDefaultRuntime,
            vec![("agent", text(agent))],
        ),
        ProblemKind::CommandNotFound { command, agent } => (
            Message::CommandNotFound,
            vec![("command", text(command)), ("agent", text(agent))],
        ),
        ProblemKind::UnknownTool { name, tools } => (
            Message::UnknownTool,
            vec![("name", text(name)), ("tools", list(tools))],
        ),
        ProblemKind::UnknownLogo { name, logos } => (
            Message::UnknownLogo,
            vec![("name", text(name)), ("logos", list(logos))],
        ),
        ProblemKind::Other { detail } => (Message::Other, vec![("detail", text(detail))]),
    }
}

/// `template` with each `{name}` replaced by its value. Values are inserted once, never read as
/// templates, so a value holding braces is shown as it is.
fn render(template: &str, variables: &[(&str, String)]) -> String {
    let mut text = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        let name = &rest[open + 1..open + close];
        text.push_str(&rest[..open]);
        match variables.iter().find(|(variable, _)| *variable == name) {
            Some((_, value)) => text.push_str(value),
            None => text.push_str(&rest[open..=open + close]),
        }
        rest = &rest[open + close + 1..];
    }
    text.push_str(rest);
    text
}

/// `line 12 — agents[0].name: message`, or its French form (`ligne 12 — … : …`).
pub(crate) fn describe(line: usize, path: &str, message: &str, language: Language) -> String {
    let (line_word, separator) = match language {
        Language::En => ("line", ": "),
        Language::Fr => ("ligne", " : "),
    };
    let place = if line > 0 {
        format!("{line_word} {line} — ")
    } else {
        String::new()
    };
    if path.is_empty() {
        format!("{place}{message}")
    } else {
        format!("{place}{path}{separator}{message}")
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// The `{variables}` of a template.
    fn variables(template: &str) -> BTreeSet<&str> {
        template
            .split('{')
            .skip(1)
            .filter_map(|part| part.split_once('}').map(|(name, _)| name))
            .collect()
    }

    #[test]
    fn every_message_has_a_french_text_with_the_same_variables() {
        for &key in ALL {
            let (english, french) = (template(key, Language::En), template(key, Language::Fr));
            assert!(!english.is_empty() && !french.is_empty(), "{key:?}");
            assert_eq!(variables(english), variables(french), "{key:?}");
            if key != Message::Other {
                assert_ne!(english, french, "{key:?} is not translated");
            }
        }
    }

    #[test]
    fn rendering_fills_every_variable() {
        let kinds = [
            ProblemKind::UnknownKey {
                key: "comand".into(),
                suggestion: Some("command".into()),
            },
            ProblemKind::NotOneOf {
                value: "blue".into(),
                choices: vec!["system".into(), "light".into(), "dark".into()],
            },
            ProblemKind::CommandNotFound {
                command: "mm".into(),
                agent: "alice".into(),
            },
            ProblemKind::UnsupportedRuntime {
                agent: "alice".into(),
                runtime: "local".into(),
            },
        ];
        for kind in &kinds {
            for language in [Language::En, Language::Fr] {
                let text = message(kind, language);
                assert!(!text.contains('{') && !text.contains('}'), "{text}");
            }
        }
        assert_eq!(
            message(&kinds[1], Language::En),
            "\"blue\" is not a possible value; choose among: system, light, dark"
        );
    }

    #[test]
    fn a_value_with_braces_is_not_read_as_a_variable() {
        let kind = ProblemKind::Syntax {
            detail: "unexpected {value}".into(),
        };
        assert_eq!(
            message(&kind, Language::En),
            "the file is not valid YAML: unexpected {value}"
        );
    }

    #[test]
    fn the_go_formats_are_kept() {
        assert_eq!(
            describe(4, "agents[0].comand", "m", Language::En),
            "line 4 — agents[0].comand: m"
        );
        assert_eq!(
            describe(6, "agents[0].comand", "m", Language::Fr),
            "ligne 6 — agents[0].comand : m"
        );
        assert_eq!(describe(0, "", "m", Language::En), "m");
    }
}

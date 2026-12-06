// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Errors in plain words (Go: `lib/errors.ts`, `chat/ErrorText.svelte`): the message and the
//! action of each entry of the catalogue, and [`ErrorText`], which shows them with the technical
//! text folded below.
//!
//! `sidekicks_app::errors` says which entry an error is ([`Explanation`]); this module writes
//! it in the language of the interface. An error that is no known one is shown as it is.

mod error_text;
mod style;

use sidekicks_app::errors::{ErrorKind, Explanation};

pub use error_text::{ErrorText, ErrorTextProps};
pub use sidekicks_app::errors::explain;

use crate::i18n::{Language, Text};

/// The message and the action of an entry of the catalogue; `None` for
/// [`ErrorKind::Unknown`].
///
/// ```
/// use sidekicks_app::errors::ErrorKind;
/// use sidekicks_ui::errors::texts;
/// use sidekicks_ui::i18n::Text;
///
/// assert_eq!(texts(ErrorKind::AgentStopped), Some((Text::ErrorAgentStopped, Text::ErrorAgentStoppedAction)));
/// assert_eq!(texts(ErrorKind::Unknown), None);
/// ```
#[must_use]
pub fn texts(kind: ErrorKind) -> Option<(Text, Text)> {
    use ErrorKind as K;
    use Text as T;
    Some(match kind {
        K::SbxNotSignedIn => (T::ErrorSbxNotSignedIn, T::ErrorSbxNotSignedInAction),
        K::SbxMissing => (T::ErrorSbxMissing, T::ErrorSbxMissingAction),
        K::SandboxMissing => (T::ErrorSandboxMissing, T::ErrorSandboxMissingAction),
        K::UnsupportedRuntime => (T::ErrorUnsupportedRuntime, T::ErrorUnsupportedRuntimeAction),
        K::ProgramNotFound => (T::ErrorProgramNotFound, T::ErrorProgramNotFoundAction),
        K::ProgramNotExecutable => (
            T::ErrorProgramNotExecutable,
            T::ErrorProgramNotExecutableAction,
        ),
        K::StartFailed => (T::ErrorStartFailed, T::ErrorStartFailedAction),
        K::NoAnswer => (T::ErrorNoAnswer, T::ErrorNoAnswerAction),
        K::ProtocolRefused => (T::ErrorProtocolRefused, T::ErrorProtocolRefusedAction),
        K::AuthRequired => (T::ErrorAuthRequired, T::ErrorAuthRequiredAction),
        K::Unreachable => (T::ErrorUnreachable, T::ErrorUnreachableAction),
        K::AgentStopped => (T::ErrorAgentStopped, T::ErrorAgentStoppedAction),
        K::AgentReported => (T::ErrorAgentReported, T::ErrorAgentReportedAction),
        K::StoppedWhileStarting => (
            T::ErrorStoppedWhileStarting,
            T::ErrorStoppedWhileStartingAction,
        ),
        K::UnknownAgent => (T::ErrorUnknownAgent, T::ErrorUnknownAgentAction),
        K::LimitReached => (T::ErrorLimitReached, T::ErrorLimitReachedAction),
        K::ShuttingDown => (T::ErrorShuttingDown, T::ErrorShuttingDownAction),
        K::ConfigInvalid => (T::ErrorConfigInvalid, T::ErrorConfigInvalidAction),
        K::ConfigUnreadable => (T::ErrorConfigUnreadable, T::ErrorConfigUnreadableAction),
        K::ConfigUnwritable => (T::ErrorConfigUnwritable, T::ErrorConfigUnwritableAction),
        K::Unknown => return None,
    })
}

/// What went wrong, in `language`: the message of its entry, or the error's own text when it is
/// no known one.
///
/// ```
/// use sidekicks_ui::errors::{explain, message};
/// use sidekicks_ui::i18n::Language;
///
/// let explanation = explain("unknown agent: zoe");
/// assert_eq!(message(&explanation, Language::English), "The agent zoe is not in the configuration.");
/// assert_eq!(message(&explain("odd"), Language::French), "odd");
/// ```
#[must_use]
pub fn message(explanation: &Explanation, language: Language) -> String {
    texts(explanation.kind()).map_or_else(
        || explanation.detail().to_owned(),
        |(text, _)| text.render(language, &explanation.values()),
    )
}

/// What to do, in `language`; `None` for an error that is no known one.
///
/// ```
/// use sidekicks_ui::errors::{action, explain};
/// use sidekicks_ui::i18n::Language;
///
/// let explanation = explain("too many agents running: 2 agent(s) busy (a, b), the limit is 2");
/// assert!(action(&explanation, Language::English).unwrap().contains("Agents panel"));
/// assert_eq!(action(&explain("odd"), Language::English), None);
/// ```
#[must_use]
pub fn action(explanation: &Explanation, language: Language) -> Option<String> {
    texts(explanation.kind()).map(|(_, text)| text.render(language, &explanation.values()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::variables;

    #[test]
    fn every_known_entry_has_a_message_and_an_action_using_only_its_values() {
        for &kind in ErrorKind::ALL {
            let Some((message, action)) = texts(kind) else {
                assert_eq!(kind, ErrorKind::Unknown);
                continue;
            };
            for text in [message, action] {
                for language in [Language::English, Language::French] {
                    for name in variables(text.template(language)) {
                        assert!(kind.variables().contains(&name), "{kind:?}: {name}");
                    }
                }
            }
            for name in kind.variables() {
                assert!(
                    variables(message.template(Language::English)).contains(name),
                    "{kind:?}: the message names {name}"
                );
            }
        }
    }

    #[test]
    fn the_values_fill_the_texts_in_both_languages() {
        let explanation = explain("sandbox \"milo\" not found");
        assert_eq!(
            message(&explanation, Language::French),
            "La sandbox sbx milo n'existe pas."
        );
        assert!(
            action(&explanation, Language::English)
                .unwrap()
                .contains("sbx env create")
        );
    }
}

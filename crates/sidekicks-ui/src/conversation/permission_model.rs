// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What a permission card reads off a request: the sentence saying what the agent wants to do,
//! the detail that matters, whether it may destroy data, the words of each answer and of the
//! outcome.
//!
//! Go reference: `frontend/src/lib/chat/PermissionCard.svelte`, `frontend/src/lib/tools.ts`
//! (`describeAction`, `mainDetail`, `isIrreversible`).

use sidekicks_app::conversation::{
    Outcome, Permission, PermissionKind, PermissionOption, PermissionRequest, ToolKind,
};

use crate::i18n::Text;

/// A permission request of the conversation and, once it ended, how.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AskedPermission {
    /// The request.
    pub permission: Permission,
    /// How it ended; `None` while it waits for the person.
    pub outcome: Option<Outcome>,
}

/// The sentence saying what the agent wants to do, from the kind of the call ("{agent} wants to
/// run a command"); a call of no known kind "wants to use a tool".
///
/// ```
/// use sidekicks_app::conversation::ToolKind;
/// use sidekicks_ui::conversation::asks;
/// use sidekicks_ui::i18n::{Language, Text};
///
/// assert_eq!(asks(Some(ToolKind::Execute)), Text::PermissionAsksExecute);
/// let sentence = asks(None).render(Language::English, &[("agent", "alice")]);
/// assert_eq!(sentence, "alice wants to use a tool");
/// ```
#[must_use]
pub fn asks(kind: Option<ToolKind>) -> Text {
    match kind.unwrap_or(ToolKind::Other) {
        ToolKind::Read => Text::PermissionAsksRead,
        ToolKind::Edit => Text::PermissionAsksEdit,
        ToolKind::Delete => Text::PermissionAsksDelete,
        ToolKind::Move => Text::PermissionAsksMove,
        ToolKind::Search => Text::PermissionAsksSearch,
        ToolKind::Execute => Text::PermissionAsksExecute,
        ToolKind::Think => Text::PermissionAsksThink,
        ToolKind::Fetch => Text::PermissionAsksFetch,
        ToolKind::SwitchMode => Text::PermissionAsksSwitchMode,
        ToolKind::Other => Text::PermissionAsksOther,
    }
}

/// The one detail a person needs to decide: what the call was given (the command, the file…),
/// else the first file it touches, else its title.
///
/// ```
/// use sidekicks_app::conversation::{PermissionRequest, SessionId};
/// use sidekicks_ui::conversation::main_detail;
///
/// let mut request = PermissionRequest::new(SessionId("s".into()), "t1");
/// request.title = "bash: ls".into();
/// assert_eq!(main_detail(&request), "bash: ls");
/// request.input = Some("ls -la".into());
/// assert_eq!(main_detail(&request), "ls -la");
/// ```
#[must_use]
pub fn main_detail(request: &PermissionRequest) -> String {
    request
        .input
        .clone()
        .or_else(|| {
            request
                .locations
                .first()
                .map(|path| path.display().to_string())
        })
        .unwrap_or_else(|| request.title.clone())
}

/// Programs that destroy or overwrite data when they are the command run.
const DESTRUCTIVE: [&str; 9] = [
    "rm", "rmdir", "mv", "dd", "mkfs", "shred", "truncate", "chmod", "chown",
];

/// What `git` must not be asked without a warning.
const DESTRUCTIVE_GIT: [&str; 3] = ["reset", "clean", "push"];

/// Whether the call may destroy data: a deletion, or a command whose program (at the start, or
/// after `;`, `&`, `|` or `(`, possibly under `sudo`) is one of [`DESTRUCTIVE`]'s list or
/// `git reset/clean/push`, or that overwrites a file with `>` (`2>&1` and the like do not).
/// The list is short on purpose: a warning on everything is a warning nobody reads.
///
/// ```
/// use sidekicks_app::conversation::{PermissionRequest, SessionId, ToolKind};
/// use sidekicks_ui::conversation::is_irreversible;
///
/// let command = |text: &str| PermissionRequest {
///     kind: Some(ToolKind::Execute),
///     input: Some(text.into()),
///     ..PermissionRequest::new(SessionId("s".into()), "t1")
/// };
/// assert!(is_irreversible(&command("cd build && sudo rm -rf *")));
/// assert!(!is_irreversible(&command("grep rm notes.txt")));
/// ```
#[must_use]
pub fn is_irreversible(request: &PermissionRequest) -> bool {
    match request.kind {
        Some(ToolKind::Delete) => true,
        Some(ToolKind::Execute) => {
            let command = main_detail(request);
            runs_destructive_program(&command) || overwrites_a_file(&command)
        }
        _ => false,
    }
}

/// Whether a program of `command`, in command position, is destructive.
fn runs_destructive_program(command: &str) -> bool {
    command.split([';', '&', '|', '(']).any(|segment| {
        let mut words = segment.split_whitespace().peekable();
        if words.peek() == Some(&"sudo") {
            words.next();
        }
        match words.next() {
            Some("git") => words
                .next()
                .is_some_and(|verb| DESTRUCTIVE_GIT.contains(&verb)),
            Some(program) => DESTRUCTIVE.contains(&program) || program.starts_with("mkfs."),
            None => false,
        }
    })
}

/// Whether `command` redirects an output into a file (`> notes.txt`), which overwrites it; a
/// redirection to another stream (`2>&1`, `&>`) or of a numbered stream (`2>`) does not count.
fn overwrites_a_file(command: &str) -> bool {
    command.char_indices().any(|(index, character)| {
        if character != '>' {
            return false;
        }
        let before = command[..index].chars().next_back();
        let after = command[index + 1..].trim_start().chars().next();
        before.is_some_and(|before| !before.is_ascii_digit() && before != '&')
            && after.is_some_and(|after| after != '&')
    })
}

/// The words of an answer, whatever the agent calls it: what it does, in plain words.
///
/// ```
/// use sidekicks_app::conversation::PermissionKind;
/// use sidekicks_ui::conversation::option_text;
/// use sidekicks_ui::i18n::Language;
///
/// let words = option_text(PermissionKind::RejectAlways).render(Language::English, &[]);
/// assert_eq!(words, "Refuse for this session");
/// ```
#[must_use]
pub fn option_text(kind: PermissionKind) -> Text {
    match kind {
        PermissionKind::AllowOnce => Text::PermissionAllowOnce,
        PermissionKind::AllowAlways => Text::PermissionAllowAlways,
        PermissionKind::RejectAlways => Text::PermissionRejectAlways,
        PermissionKind::RejectOnce => Text::PermissionRejectOnce,
    }
}

/// Whether `option` is one of the two main answers of `request`, drawn more strongly than the
/// others: the first allow (once, else always) and the plain refusal (never in this session
/// when offered, else once: [`PermissionRequest::reject_option`]).
///
/// ```
/// use sidekicks_app::conversation::{PermissionKind, PermissionOption, PermissionRequest, SessionId};
/// use sidekicks_ui::conversation::is_main_option;
///
/// let option = |id: &str, kind| PermissionOption { id: id.into(), name: id.into(), kind };
/// let request = PermissionRequest {
///     options: vec![option("no", PermissionKind::RejectOnce), option("never", PermissionKind::RejectAlways)],
///     ..PermissionRequest::new(SessionId("s".into()), "t1")
/// };
/// assert!(is_main_option(&request, &request.options[1]));
/// assert!(!is_main_option(&request, &request.options[0]));
/// ```
#[must_use]
pub fn is_main_option(request: &PermissionRequest, option: &PermissionOption) -> bool {
    let ordered = request.ordered_options();
    let main_allow = ordered.iter().find(|offered| !offered.kind.is_reject());
    let main = if option.kind.is_reject() {
        request.reject_option()
    } else {
        main_allow.copied()
    };
    main.is_some_and(|main| main.id == option.id)
}

/// The words of how a request ended.
///
/// ```
/// use sidekicks_app::conversation::{Outcome, PermissionKind};
/// use sidekicks_ui::conversation::outcome_text;
/// use sidekicks_ui::i18n::Text;
///
/// let never = Outcome::Selected { option: "never".into(), kind: PermissionKind::RejectAlways };
/// assert_eq!(outcome_text(&never), Text::PermissionRefusedAlways);
/// assert_eq!(outcome_text(&Outcome::Cancelled), Text::PermissionCancelled);
/// ```
#[must_use]
pub fn outcome_text(outcome: &Outcome) -> Text {
    match outcome {
        Outcome::Selected { kind, .. } => match kind {
            PermissionKind::AllowOnce => Text::PermissionAllowedOnce,
            PermissionKind::AllowAlways => Text::PermissionAllowedAlways,
            PermissionKind::RejectOnce => Text::PermissionRefusedOnce,
            PermissionKind::RejectAlways => Text::PermissionRefusedAlways,
        },
        Outcome::Cancelled => Text::PermissionCancelled,
    }
}

/// The value of the card's `data-state`, which the style sheet selects on: `waiting`,
/// `allowed`, `refused` or `cancelled`.
///
/// ```
/// use sidekicks_app::conversation::Outcome;
/// use sidekicks_ui::conversation::outcome_name;
///
/// assert_eq!(outcome_name(None), "waiting");
/// assert_eq!(outcome_name(Some(&Outcome::Cancelled)), "cancelled");
/// ```
#[must_use]
pub fn outcome_name(outcome: Option<&Outcome>) -> &'static str {
    match outcome {
        None => "waiting",
        Some(Outcome::Selected { kind, .. }) if kind.is_reject() => "refused",
        Some(Outcome::Selected { .. }) => "allowed",
        Some(Outcome::Cancelled) => "cancelled",
    }
}

/// The value of an answer button's `data-kind`.
#[must_use]
pub fn kind_name(kind: PermissionKind) -> &'static str {
    match kind {
        PermissionKind::AllowOnce => "allow_once",
        PermissionKind::AllowAlways => "allow_always",
        PermissionKind::RejectOnce => "reject_once",
        PermissionKind::RejectAlways => "reject_always",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sidekicks_app::conversation::SessionId;

    fn command(text: &str) -> PermissionRequest {
        PermissionRequest {
            kind: Some(ToolKind::Execute),
            input: Some(text.into()),
            ..PermissionRequest::new(SessionId("s".into()), "t1")
        }
    }

    #[test]
    fn destructive_programs_in_command_position_warn() {
        for text in [
            "rm -f *.tmp",
            "ls; mv a b",
            "true || rmdir old",
            "(dd if=/dev/zero of=disk)",
            "sudo chmod 000 secret",
            "mkfs.ext4 /dev/sda1",
            "git reset --hard",
            "git push --force",
        ] {
            assert!(is_irreversible(&command(text)), "{text}");
        }
    }

    #[test]
    fn harmless_commands_do_not_warn() {
        for text in [
            "ls -la",
            "grep rm notes.txt",
            "git status",
            "cargo test 2>&1",
            "make 2> errors.log",
            "echo hi &> all.log",
        ] {
            assert!(!is_irreversible(&command(text)), "{text}");
        }
    }

    #[test]
    fn overwriting_a_file_warns() {
        assert!(is_irreversible(&command("echo hello > notes.md")));
        assert!(is_irreversible(&command("sort list >> sorted")));
    }

    #[test]
    fn a_deletion_always_warns_and_a_read_never_does() {
        let mut request = command("rm -rf /");
        request.kind = Some(ToolKind::Delete);
        request.input = Some("notes.md".into());
        assert!(is_irreversible(&request));
        request.kind = Some(ToolKind::Read);
        assert!(!is_irreversible(&request));
    }

    #[test]
    fn the_first_file_is_the_detail_when_there_is_no_input() {
        let mut request = PermissionRequest::new(SessionId("s".into()), "t1");
        request.title = "Edit".into();
        request.locations = vec!["/workspace/notes.md".into()];
        assert_eq!(main_detail(&request), "/workspace/notes.md");
    }

    #[test]
    fn allow_always_is_main_only_without_allow_once() {
        let option = |id: &str, kind| PermissionOption {
            id: id.into(),
            name: id.into(),
            kind,
        };
        let mut request = PermissionRequest {
            options: vec![
                option("always", PermissionKind::AllowAlways),
                option("once", PermissionKind::AllowOnce),
            ],
            ..PermissionRequest::new(SessionId("s".into()), "t1")
        };
        assert!(is_main_option(&request, &request.options[1]));
        assert!(!is_main_option(&request, &request.options[0]));
        request.options.remove(1);
        assert!(is_main_option(&request, &request.options[0]));
    }
}

// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What a tool call card reads off a call: the words of its kind and status, whether it starts
//! folded, how much of its output and of its diffs it shows.
//!
//! Go reference: `frontend/src/lib/chat/ToolCallCard.svelte`, `frontend/src/lib/tools.ts`.

use sidekicks_app::conversation::{DiffLine, LineChange, ToolCall, ToolKind, ToolStatus};

use crate::i18n::Text;

/// A card whose output has more lines than this starts folded.
pub const FOLD_AFTER_LINES: usize = 20;

/// A card whose output has more characters than this starts folded (one very long line).
pub const FOLD_AFTER_CHARS: usize = 2_000;

/// At most this many lines of an output are shown; a note says how many more there are.
pub const OUTPUT_SHOWN_LINES: usize = 200;

/// At most this many characters of an output are shown.
pub const OUTPUT_SHOWN_CHARS: usize = 20_000;

/// The unchanged lines kept around each change of a diff.
pub const DIFF_CONTEXT: usize = 3;

/// At most this many rows of one diff are shown; a note says how many more there are.
pub const DIFF_SHOWN_ROWS: usize = 300;

/// Whether the card of `call` starts folded: when its output is long (more than
/// [`FOLD_AFTER_LINES`] lines or [`FOLD_AFTER_CHARS`] characters).
///
/// ```
/// use sidekicks_app::conversation::ToolCall;
/// use sidekicks_ui::conversation::starts_folded;
///
/// let mut call = ToolCall::new("t1", "ls");
/// call.output = "a\nb".into();
/// assert!(!starts_folded(&call));
/// call.output = "line\n".repeat(21);
/// assert!(starts_folded(&call));
/// ```
#[must_use]
pub fn starts_folded(call: &ToolCall) -> bool {
    call.output.lines().count() > FOLD_AFTER_LINES || call.output.chars().count() > FOLD_AFTER_CHARS
}

/// The part of `text` shown — at most `max_lines` lines and `max_chars` characters — and the
/// number of lines left out (a line cut in the middle counts as left out).
///
/// ```
/// use sidekicks_ui::conversation::clip;
///
/// assert_eq!(clip("a\nb\nc", 2, 100), ("a\nb", 1));
/// assert_eq!(clip("a\nb", 5, 100), ("a\nb", 0));
/// assert_eq!(clip("abcdef", 5, 3), ("abc", 1));
/// ```
#[must_use]
pub fn clip(text: &str, max_lines: usize, max_chars: usize) -> (&str, usize) {
    let by_lines = text
        .match_indices('\n')
        .nth(max_lines.saturating_sub(1))
        .map_or(text.len(), |(index, _)| index);
    let by_chars = text
        .char_indices()
        .nth(max_chars)
        .map_or(text.len(), |(index, _)| index);
    let end = by_lines.min(by_chars);
    if end == text.len() {
        return (text, 0);
    }
    let shown = &text[..end];
    let shown_whole = shown.lines().count() - usize::from(!text[end..].starts_with('\n'));
    (shown, text.lines().count() - shown_whole)
}

/// A row of a diff as a card shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiffRow {
    /// A line kept, added or removed.
    Line(DiffLine),
    /// This many unchanged lines left out.
    Skipped(usize),
}

/// The rows of a diff: the changed lines with [`DIFF_CONTEXT`] unchanged lines around each
/// change; a longer run of unchanged lines is left out, counted.
///
/// ```
/// use sidekicks_app::conversation::Diff;
/// use sidekicks_ui::conversation::{DiffRow, diff_rows};
///
/// let old: Vec<String> = (1..=10).map(|n| n.to_string()).collect();
/// let mut new = old.clone();
/// new[9] = "ten".into();
/// let rows = diff_rows(&Diff::new("f", Some(&old.join("\n")), new.join("\n")).lines());
/// assert_eq!(rows[0], DiffRow::Skipped(6));
/// assert_eq!(rows.len(), 1 + 3 + 2);
/// ```
#[must_use]
pub fn diff_rows(lines: &[DiffLine]) -> Vec<DiffRow> {
    let near_change = |index: usize| {
        let from = index.saturating_sub(DIFF_CONTEXT);
        let to = (index + DIFF_CONTEXT + 1).min(lines.len());
        lines[from..to]
            .iter()
            .any(|line| line.change != LineChange::Same)
    };
    let mut rows = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if near_change(index) {
            rows.push(DiffRow::Line(line.clone()));
        } else if let Some(DiffRow::Skipped(count)) = rows.last_mut() {
            *count += 1;
        } else {
            rows.push(DiffRow::Skipped(1));
        }
    }
    rows
}

/// The word for the kind of a tool call.
///
/// ```
/// use sidekicks_app::conversation::ToolKind;
/// use sidekicks_ui::conversation::tool_kind;
/// use sidekicks_ui::i18n::Text;
///
/// assert_eq!(tool_kind(ToolKind::Execute), Text::ToolKindExecute);
/// ```
#[must_use]
pub fn tool_kind(kind: ToolKind) -> Text {
    match kind {
        ToolKind::Read => Text::ToolKindRead,
        ToolKind::Edit => Text::ToolKindEdit,
        ToolKind::Delete => Text::ToolKindDelete,
        ToolKind::Move => Text::ToolKindMove,
        ToolKind::Search => Text::ToolKindSearch,
        ToolKind::Execute => Text::ToolKindExecute,
        ToolKind::Think => Text::ToolKindThink,
        ToolKind::Fetch => Text::ToolKindFetch,
        ToolKind::SwitchMode => Text::ToolKindSwitchMode,
        ToolKind::Other => Text::ToolKindOther,
    }
}

/// The value of the card's `data-status`, which the style sheet selects on.
///
/// ```
/// use sidekicks_app::conversation::ToolStatus;
/// use sidekicks_ui::conversation::status_name;
///
/// assert_eq!(status_name(ToolStatus::InProgress), "in_progress");
/// ```
#[must_use]
pub fn status_name(status: ToolStatus) -> &'static str {
    match status {
        ToolStatus::Pending => "pending",
        ToolStatus::InProgress => "in_progress",
        ToolStatus::Completed => "completed",
        ToolStatus::Failed => "failed",
    }
}

/// The mark before the status word: ○ waiting, ⏵ running, ✓ done, ✕ failed.
#[must_use]
pub fn status_mark(status: ToolStatus) -> char {
    match status {
        ToolStatus::Pending => '○',
        ToolStatus::InProgress => '⏵',
        ToolStatus::Completed => '✓',
        ToolStatus::Failed => '✕',
    }
}

/// What the card's header calls the call: its title, else its input, else its first file;
/// empty when the agent said none of them.
///
/// ```
/// use sidekicks_app::conversation::ToolCall;
/// use sidekicks_ui::conversation::card_title;
///
/// let mut call = ToolCall::new("t1", "");
/// call.input = Some("ls -la".into());
/// assert_eq!(card_title(&call), "ls -la");
/// ```
#[must_use]
pub fn card_title(call: &ToolCall) -> String {
    if !call.title.is_empty() {
        return call.title.clone();
    }
    call.input
        .clone()
        .or_else(|| {
            call.locations
                .first()
                .map(|path| path.display().to_string())
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use sidekicks_app::conversation::Diff;

    #[test]
    fn a_long_line_folds_the_card_too() {
        let mut call = ToolCall::new("t1", "cat");
        call.output = "x".repeat(FOLD_AFTER_CHARS + 1);
        assert!(starts_folded(&call));
        call.output = "line\n".repeat(FOLD_AFTER_LINES);
        assert!(!starts_folded(&call));
    }

    #[test]
    fn clipping_counts_the_lines_left_out() {
        let text = (1..=10)
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(clip(&text, 4, 1_000), ("1\n2\n3\n4", 6));
        assert_eq!(clip(&text, 100, 1_000), (text.as_str(), 0));
        assert_eq!(clip("abc\ndef", 10, 5), ("abc\nd", 1));
        assert_eq!(clip("", 3, 3), ("", 0));
    }

    #[test]
    fn changes_far_apart_keep_their_context_and_skip_the_middle() {
        let old: Vec<String> = (1..=20).map(|n| n.to_string()).collect();
        let mut new = old.clone();
        new[0] = "one".into();
        new[19] = "twenty".into();
        let rows = diff_rows(&Diff::new("f", Some(&old.join("\n")), new.join("\n")).lines());
        let skipped: Vec<usize> = rows
            .iter()
            .filter_map(|row| match row {
                DiffRow::Skipped(count) => Some(*count),
                DiffRow::Line(_) => None,
            })
            .collect();
        assert_eq!(skipped, [12]);
        assert_eq!(rows.len(), 2 + 3 + 1 + 3 + 2);
    }

    #[test]
    fn a_new_file_is_shown_whole() {
        let rows = diff_rows(&Diff::new("f", None, "a\nb").lines());
        assert!(
            rows.iter()
                .all(|row| matches!(row, DiffRow::Line(line) if line.change == LineChange::Added))
        );
    }

    #[test]
    fn the_title_falls_back_on_the_first_file() {
        let mut call = ToolCall::new("t1", "");
        call.locations = vec!["src/main.rs".into()];
        assert_eq!(card_title(&call), "src/main.rs");
        assert_eq!(card_title(&ToolCall::new("t2", "")), "");
    }
}

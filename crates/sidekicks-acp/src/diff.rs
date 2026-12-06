// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Diff`]: a change a tool call makes, or proposes, to a file, and its lines
//! ([`Diff::lines`]).
//!
//! Go reference: `internal/acp/session.go` (`Diff`) and `diffLines` of `frontend/src/lib/tools.ts`.

use std::path::PathBuf;

/// Beyond this many cells (lines of the old text × lines of the new one, once the lines both
/// share at their start and end are set aside), the middle of a diff is not aligned line by line
/// any more: it is shown removed whole, then added whole. It bounds the memory and the time a
/// huge change costs.
pub const ALIGN_LIMIT: usize = 4_000_000;

/// A change of one file by a tool call.
///
/// ```
/// use sidekicks_acp::{Diff, LineChange};
///
/// let diff = Diff::new("notes.md", Some("a\nb"), "a\nc");
/// let changes: Vec<LineChange> = diff.lines().iter().map(|line| line.change).collect();
/// assert_eq!(changes, [LineChange::Same, LineChange::Removed, LineChange::Added]);
/// assert!(!diff.is_new_file());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    /// The file changed.
    pub path: PathBuf,
    /// Its text before; `None` when the tool creates the file.
    pub old_text: Option<String>,
    /// Its text after.
    pub new_text: String,
}

/// What became of a line in a [`Diff`].
///
/// ```
/// use sidekicks_acp::LineChange;
///
/// assert_eq!(LineChange::Added.mark(), '+');
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineChange {
    /// In both texts.
    Same,
    /// Only in the new text.
    Added,
    /// Only in the old text.
    Removed,
}

impl LineChange {
    /// The mark a line of this kind starts with in a diff: `+`, `-` or a space.
    ///
    /// ```
    /// use sidekicks_acp::LineChange;
    ///
    /// assert_eq!(LineChange::Removed.mark(), '-');
    /// assert_eq!(LineChange::Same.mark(), ' ');
    /// ```
    #[must_use]
    pub const fn mark(self) -> char {
        match self {
            LineChange::Same => ' ',
            LineChange::Added => '+',
            LineChange::Removed => '-',
        }
    }
}

/// One line of a [`Diff`].
///
/// ```
/// use sidekicks_acp::{DiffLine, LineChange};
///
/// let line = DiffLine { change: LineChange::Added, text: "c".into() };
/// assert_eq!(line.text, "c");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffLine {
    /// Whether the line was kept, added or removed.
    pub change: LineChange,
    /// The line, without its end of line.
    pub text: String,
}

impl Diff {
    /// The change of `path` from `old_text` (`None` for a new file) to `new_text`.
    ///
    /// ```
    /// use sidekicks_acp::Diff;
    ///
    /// assert!(Diff::new("new.txt", None, "hello").is_new_file());
    /// ```
    pub fn new(
        path: impl Into<PathBuf>,
        old_text: Option<&str>,
        new_text: impl Into<String>,
    ) -> Self {
        Self {
            path: path.into(),
            old_text: old_text.map(str::to_owned),
            new_text: new_text.into(),
        }
    }

    /// Whether the tool creates the file.
    ///
    /// ```
    /// use sidekicks_acp::Diff;
    ///
    /// assert!(!Diff::new("a.txt", Some(""), "x").is_new_file());
    /// ```
    #[must_use]
    pub fn is_new_file(&self) -> bool {
        self.old_text.is_none()
    }

    /// The lines of the change, in the order of the files: the lines kept, and the lines removed
    /// before the lines added that replace them. The fewest lines are marked changed (longest
    /// common subsequence), except past [`ALIGN_LIMIT`].
    ///
    /// ```
    /// use sidekicks_acp::{Diff, LineChange};
    ///
    /// let added = Diff::new("new.txt", None, "one\ntwo").lines();
    /// assert!(added.iter().all(|line| line.change == LineChange::Added));
    /// assert_eq!(added.len(), 2);
    /// ```
    #[must_use]
    pub fn lines(&self) -> Vec<DiffLine> {
        let old = split(self.old_text.as_deref().unwrap_or_default());
        let new = split(&self.new_text);
        let head = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
        let tail = old[head..]
            .iter()
            .rev()
            .zip(new[head..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        let mut lines = Vec::with_capacity(old.len().max(new.len()));
        lines.extend(old[..head].iter().map(|text| line(LineChange::Same, text)));
        middle(
            &old[head..old.len() - tail],
            &new[head..new.len() - tail],
            &mut lines,
        );
        lines.extend(
            old[old.len() - tail..]
                .iter()
                .map(|text| line(LineChange::Same, text)),
        );
        lines
    }
}

/// The lines of `text`; none for an empty text.
fn split(text: &str) -> Vec<&str> {
    if text.is_empty() {
        Vec::new()
    } else {
        text.split('\n').collect()
    }
}

fn line(change: LineChange, text: &str) -> DiffLine {
    DiffLine {
        change,
        text: text.to_owned(),
    }
}

/// The lines of the part of the change between the lines shared at the start and at the end.
fn middle(old: &[&str], new: &[&str], lines: &mut Vec<DiffLine>) {
    if old.len().saturating_mul(new.len()) > ALIGN_LIMIT {
        lines.extend(old.iter().map(|text| line(LineChange::Removed, text)));
        lines.extend(new.iter().map(|text| line(LineChange::Added, text)));
        return;
    }
    // common[i][j]: the length of the longest common subsequence of old[i..] and new[j..].
    let width = new.len() + 1;
    let mut common = vec![0_usize; (old.len() + 1) * width];
    for i in (0..old.len()).rev() {
        for j in (0..new.len()).rev() {
            common[i * width + j] = if old[i] == new[j] {
                common[(i + 1) * width + j + 1] + 1
            } else {
                common[(i + 1) * width + j].max(common[i * width + j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    while i < old.len() || j < new.len() {
        if i < old.len() && j < new.len() && old[i] == new[j] {
            lines.push(line(LineChange::Same, old[i]));
            i += 1;
            j += 1;
        } else if i < old.len()
            && (j == new.len() || common[(i + 1) * width + j] >= common[i * width + j + 1])
        {
            lines.push(line(LineChange::Removed, old[i]));
            i += 1;
        } else {
            lines.push(line(LineChange::Added, new[j]));
            j += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marked(diff: &Diff) -> Vec<String> {
        diff.lines()
            .iter()
            .map(|line| format!("{}{}", line.change.mark(), line.text))
            .collect()
    }

    #[test]
    fn removed_lines_come_before_the_lines_that_replace_them() {
        let diff = Diff::new("f", Some("a\nb\nc\nd"), "a\nB\nc\nd\ne");
        assert_eq!(marked(&diff), [" a", "-b", "+B", " c", " d", "+e"]);
    }

    #[test]
    fn a_deleted_text_is_all_removed_and_an_unchanged_one_all_kept() {
        assert_eq!(marked(&Diff::new("f", Some("x\ny"), "")), ["-x", "-y"]);
        assert_eq!(marked(&Diff::new("f", Some("x\ny"), "x\ny")), [" x", " y"]);
        assert_eq!(marked(&Diff::new("f", Some(""), "")), Vec::<String>::new());
    }

    #[test]
    fn the_fewest_lines_are_marked_changed() {
        let diff = Diff::new("f", Some("1\n2\n3\n4\n5"), "1\n3\n4\n6\n5");
        assert_eq!(marked(&diff), [" 1", "-2", " 3", " 4", "+6", " 5"]);
    }

    #[test]
    fn a_huge_change_is_shown_removed_then_added() {
        let old: Vec<String> = (0..2_100).map(|n| format!("old {n}")).collect();
        let new: Vec<String> = (0..2_100).map(|n| format!("new {n}")).collect();
        let diff = Diff::new("f", Some(&old.join("\n")), new.join("\n"));
        let lines = diff.lines();
        assert_eq!(lines.len(), 4_200);
        assert!(
            lines[..2_100]
                .iter()
                .all(|l| l.change == LineChange::Removed)
        );
        assert!(lines[2_100..].iter().all(|l| l.change == LineChange::Added));
    }
}

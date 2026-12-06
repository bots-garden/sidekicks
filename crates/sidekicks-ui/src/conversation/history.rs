// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`PromptHistory`]: the messages already sent, walked through with ↑ and ↓ like a shell's.

/// The person's messages of a channel, oldest first, and where ↑ and ↓ stand in them.
///
/// ↑ goes back in time; ↓ comes back, down to the draft that was being written when ↑ was
/// first pressed.
///
/// ```
/// use sidekicks_ui::conversation::PromptHistory;
///
/// let mut history = PromptHistory::new(vec!["first".into()]);
/// history.add("second");
/// assert_eq!(history.back("draft"), "second");
/// assert_eq!(history.back("second"), "first");
/// assert_eq!(history.forward().as_deref(), Some("second"));
/// assert_eq!(history.forward().as_deref(), Some("draft"));
/// assert_eq!(history.forward(), None, "already back at the draft");
/// ```
#[derive(Clone, Debug, Default)]
pub struct PromptHistory {
    entries: Vec<String>,
    position: usize,
    draft: String,
}

impl PromptHistory {
    /// A history holding `earlier`, the messages sent before (consecutive repeats dropped).
    #[must_use]
    pub fn new(earlier: Vec<String>) -> Self {
        let mut history = Self::default();
        for text in earlier {
            history.add(&text);
        }
        history
    }

    /// Adds a message just sent, unless it repeats the last one; ↑ starts from it again.
    pub fn add(&mut self, text: &str) {
        if !text.is_empty() && self.entries.last().is_none_or(|last| last != text) {
            self.entries.push(text.to_owned());
        }
        self.position = self.entries.len();
    }

    /// The message before the one shown; `current` is kept as the draft when ↑ leaves it.
    #[must_use]
    pub fn back(&mut self, current: &str) -> String {
        if self.position == self.entries.len() {
            current.clone_into(&mut self.draft);
        }
        self.position = self.position.saturating_sub(1);
        self.entries
            .get(self.position)
            .cloned()
            .unwrap_or_else(|| current.to_owned())
    }

    /// The message after the one shown, or the draft past the last one; `None` when the draft
    /// is already shown (↓ then leaves the text alone).
    #[must_use]
    pub fn forward(&mut self) -> Option<String> {
        if self.position >= self.entries.len() {
            return None;
        }
        self.position += 1;
        Some(
            self.entries
                .get(self.position)
                .cloned()
                .unwrap_or_else(|| self.draft.clone()),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_stops_at_the_oldest_message() {
        let mut history = PromptHistory::new(vec!["a".into(), "b".into()]);
        assert_eq!(history.back(""), "b");
        assert_eq!(history.back("b"), "a");
        assert_eq!(history.back("a"), "a");
    }

    #[test]
    fn an_empty_history_gives_the_text_back() {
        let mut history = PromptHistory::default();
        assert_eq!(history.back("typing"), "typing");
        assert_eq!(history.forward(), None);
    }

    #[test]
    fn repeats_are_kept_once_and_sending_starts_over_from_the_end() {
        let mut history = PromptHistory::new(vec!["a".into(), "a".into()]);
        history.add("b");
        history.add("b");
        assert_eq!(history.back(""), "b");
        assert_eq!(history.back("b"), "a");
        history.add("c");
        assert_eq!(history.back(""), "c");
    }
}

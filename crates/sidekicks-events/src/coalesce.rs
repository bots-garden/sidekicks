// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Merging adjacent events, so a burst becomes one update of the interface.

/// An event that can absorb the event that follows it.
///
/// Only events whose meaning survives the merge do it: the text printed by one terminal is
/// appended, the last state of an agent replaces the one before. A log line or a permission
/// request never merges. Merging only adjacent events keeps the order of everything else.
///
/// ```
/// use sidekicks_events::{Coalesce, CoreEvent, TerminalOutput};
///
/// let mut first = CoreEvent::TerminalOutput(TerminalOutput { terminal: "t1".into(), data: "ls".into() });
/// let second = CoreEvent::TerminalOutput(TerminalOutput { terminal: "t1".into(), data: "\n".into() });
/// assert!(first.absorb(second).is_ok());
/// assert_eq!(first, CoreEvent::TerminalOutput(TerminalOutput { terminal: "t1".into(), data: "ls\n".into() }));
/// ```
pub trait Coalesce: Sized {
    /// Merges `next` into `self` and returns `Ok(())`, or gives `next` back untouched when the two
    /// do not merge.
    ///
    /// # Errors
    ///
    /// `Err(next)` when `next` must stay a separate event.
    fn absorb(&mut self, next: Self) -> Result<(), Self>;
}

/// Merges the adjacent events of `events` that [`Coalesce`] allows, keeping the order.
///
/// ```
/// use sidekicks_events::{coalesce, AgentLog, CoreEvent, TerminalOutput};
///
/// let merged = coalesce(vec![
///     CoreEvent::TerminalOutput(TerminalOutput { terminal: "t1".into(), data: "a".into() }),
///     CoreEvent::TerminalOutput(TerminalOutput { terminal: "t1".into(), data: "b".into() }),
///     CoreEvent::AgentLog(AgentLog::new("alice", "hello")),
/// ]);
/// assert_eq!(merged.len(), 2);
/// ```
#[must_use]
pub fn coalesce<E: Coalesce>(events: Vec<E>) -> Vec<E> {
    let mut merged: Vec<E> = Vec::with_capacity(events.len());
    for event in events {
        let rest = match merged.last_mut() {
            Some(last) => last.absorb(event).err(),
            None => Some(event),
        };
        merged.extend(rest);
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test event: numbers of the same parity merge by adding up.
    #[derive(Debug, PartialEq)]
    struct Sum(u32);

    impl Coalesce for Sum {
        fn absorb(&mut self, next: Self) -> Result<(), Self> {
            if self.0 % 2 == next.0 % 2 {
                self.0 += next.0;
                Ok(())
            } else {
                Err(next)
            }
        }
    }

    #[test]
    fn nothing_in_nothing_out() {
        assert_eq!(coalesce(Vec::<Sum>::new()), []);
    }

    #[test]
    fn adjacent_events_that_merge_become_one() {
        assert_eq!(coalesce(vec![Sum(2), Sum(4), Sum(6)]), [Sum(12)]);
    }

    #[test]
    fn events_that_do_not_merge_stay_in_order() {
        assert_eq!(
            coalesce(vec![Sum(1), Sum(2), Sum(3)]),
            [Sum(1), Sum(2), Sum(3)]
        );
    }

    #[test]
    fn only_adjacent_events_merge() {
        // 2 and 4 are separated by 1: merging them would move 4 before 1.
        assert_eq!(
            coalesce(vec![Sum(2), Sum(1), Sum(4), Sum(6)]),
            [Sum(2), Sum(1), Sum(10)]
        );
    }
}

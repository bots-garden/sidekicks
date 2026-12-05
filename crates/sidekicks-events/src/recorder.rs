// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The [`Recorder`]: an emitter that keeps every event, so a test can look at what the code
//! under test reported.

use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::catalogue::{EventName, Named};
use crate::emitter::Emitter;

/// Keeps every event emitted, oldest first. Safe to share between tasks (`Arc<Recorder<E>>`).
///
/// ```
/// use sidekicks_events::{AgentLog, CoreEvent, Emitter, EventName, Recorder};
///
/// let recorder = Recorder::new();
/// recorder.emit(CoreEvent::AgentLog(AgentLog::new("alice", "listening")));
/// assert_eq!(recorder.named(EventName::AgentLog).len(), 1);
/// assert!(recorder.named(EventName::AgentState).is_empty());
/// ```
#[derive(Debug)]
pub struct Recorder<E> {
    events: Mutex<Vec<E>>,
}

impl<E> Default for Recorder<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E> Recorder<E> {
    /// An empty recorder.
    #[must_use]
    pub fn new() -> Self {
        Self {
            events: Mutex::new(Vec::new()),
        }
    }

    /// How many events were recorded.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    /// Whether nothing was recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    /// Removes and returns every recorded event, oldest first.
    pub fn take(&self) -> Vec<E> {
        std::mem::take(&mut *self.lock())
    }

    /// The recorded events, oldest first.
    #[must_use]
    pub fn all(&self) -> Vec<E>
    where
        E: Clone,
    {
        self.lock().clone()
    }

    /// The recorded events called `name`, oldest first.
    #[must_use]
    pub fn named(&self, name: EventName) -> Vec<E>
    where
        E: Clone + Named,
    {
        self.lock()
            .iter()
            .filter(|event| event.name() == name)
            .cloned()
            .collect()
    }

    // A test that panicked while holding the lock must not hide the events from the next
    // assertion: the vector is always in a consistent state, so the poison is ignored.
    fn lock(&self) -> MutexGuard<'_, Vec<E>> {
        self.events.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<E: Send> Emitter<E> for Recorder<E> {
    fn emit(&self, event: E) {
        self.lock().push(event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{AgentLog, AgentState, AgentStatus, CoreEvent};
    use std::sync::Arc;

    #[test]
    fn events_are_kept_in_the_order_they_were_emitted() {
        let recorder = Recorder::new();
        recorder.emit(1);
        recorder.emit(2);
        recorder.emit(3);
        assert_eq!(recorder.all(), [1, 2, 3]);
        assert_eq!(recorder.len(), 3);
    }

    #[test]
    fn named_keeps_only_the_events_of_that_name() {
        let recorder = Recorder::new();
        recorder.emit(CoreEvent::AgentLog(AgentLog::new("alice", "one")));
        recorder.emit(CoreEvent::AgentState(AgentState::new(
            "alice",
            AgentStatus::Ready,
        )));
        recorder.emit(CoreEvent::AgentLog(AgentLog::new("bob", "two")));
        let logs = recorder.named(EventName::AgentLog);
        assert_eq!(
            logs,
            [
                CoreEvent::AgentLog(AgentLog::new("alice", "one")),
                CoreEvent::AgentLog(AgentLog::new("bob", "two")),
            ]
        );
    }

    #[test]
    fn take_empties_the_recorder() {
        let recorder = Recorder::new();
        recorder.emit("a");
        assert_eq!(recorder.take(), ["a"]);
        assert!(recorder.is_empty());
    }

    #[test]
    fn a_recorder_shared_between_threads_keeps_every_event() {
        let recorder = Arc::new(Recorder::new());
        let threads: Vec<_> = (0..4)
            .map(|thread| {
                let recorder = recorder.clone();
                std::thread::spawn(move || {
                    for i in 0..100 {
                        recorder.emit(thread * 100 + i);
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(recorder.len(), 400);
    }
}

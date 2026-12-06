// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The channel between the domain and the interface (ADR 0006, decision 2).
//!
//! Unbounded on purpose: an agent's stream must never be slowed down by the interface. What the
//! interface cannot keep up with shows as a growing [`EventReceiver::backlog`], and
//! [`EventReceiver::next_batch`] merges the queued events before they reach the screen.
//!
//! The channel is `async-channel`, which needs no particular runtime: the same receiver is
//! awaited by a zgui UI task in the application and by `futures::executor::block_on` in tests.

use crate::coalesce::{Coalesce, coalesce};
use crate::emitter::Emitter;

/// Creates the bus: the emitter the domain gets, and the receiver the interface drains.
///
/// ```
/// use sidekicks_events::{channel, Emitter};
///
/// let (emitter, receiver) = channel::<u32>();
/// emitter.emit(1);
/// assert_eq!(receiver.backlog(), 1);
/// ```
#[must_use]
pub fn channel<E>() -> (ChannelEmitter<E>, EventReceiver<E>) {
    let (sender, receiver) = async_channel::unbounded();
    (ChannelEmitter { sender }, EventReceiver { receiver })
}

/// The domain's end of the bus. Cloning it is cheap; every clone feeds the same receiver.
#[derive(Debug)]
pub struct ChannelEmitter<E> {
    sender: async_channel::Sender<E>,
}

impl<E> Clone for ChannelEmitter<E> {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
        }
    }
}

impl<E> ChannelEmitter<E> {
    /// Whether the receiver is gone (the view that showed these events was closed): what is
    /// emitted now is dropped.
    ///
    /// ```
    /// use sidekicks_events::channel;
    ///
    /// let (emitter, receiver) = channel::<u32>();
    /// assert!(!emitter.is_closed());
    /// drop(receiver);
    /// assert!(emitter.is_closed());
    /// ```
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.sender.is_closed()
    }
}

impl<E: Send> Emitter<E> for ChannelEmitter<E> {
    /// Queues `event`. An unbounded channel is never full; when the receiver is gone (the window
    /// is closing) the event is dropped, which is what the domain wants: nobody is listening.
    fn emit(&self, event: E) {
        // The only possible error is a closed channel: see above.
        let _ = self.sender.try_send(event);
    }
}

/// The interface's end of the bus.
#[derive(Debug)]
pub struct EventReceiver<E> {
    receiver: async_channel::Receiver<E>,
}

impl<E> EventReceiver<E> {
    /// How many events are waiting. It stays near zero while the interface keeps up.
    #[must_use]
    pub fn backlog(&self) -> usize {
        self.receiver.len()
    }

    /// Waits for at least one event, then takes every event already queued and merges the
    /// adjacent ones ([`Coalesce`]). Returns `None` once every emitter is gone and the queue is
    /// empty.
    ///
    /// The interface calls it in a loop, once per wake, and applies each batch in one write: at
    /// 500 chunks per second it updates once per frame, not 500 times.
    ///
    /// ```
    /// use sidekicks_events::{channel, CoreEvent, Emitter, TerminalOutput};
    ///
    /// let (emitter, receiver) = channel();
    /// for chunk in ["a", "b", "c"] {
    ///     emitter.emit(CoreEvent::TerminalOutput(TerminalOutput { terminal: "t1".into(), data: chunk.into() }));
    /// }
    /// drop(emitter);
    ///
    /// let batch = futures::executor::block_on(receiver.next_batch());
    /// assert_eq!(batch, Some(vec![CoreEvent::TerminalOutput(TerminalOutput { terminal: "t1".into(), data: "abc".into() })]));
    /// assert_eq!(futures::executor::block_on(receiver.next_batch()), None);
    /// ```
    pub async fn next_batch(&self) -> Option<Vec<E>>
    where
        E: Coalesce,
    {
        let first = self.receiver.recv().await.ok()?;
        Some(coalesce(self.drain_after(first)))
    }

    /// Takes every event already queued, merged, without waiting; empty when nothing waits.
    ///
    /// ```
    /// use sidekicks_events::{channel, CoreEvent};
    ///
    /// let (_emitter, receiver) = channel::<CoreEvent>();
    /// assert!(receiver.try_batch().is_empty());
    /// ```
    #[must_use]
    pub fn try_batch(&self) -> Vec<E>
    where
        E: Coalesce,
    {
        match self.receiver.try_recv() {
            Ok(first) => coalesce(self.drain_after(first)),
            Err(_) => Vec::new(),
        }
    }

    fn drain_after(&self, first: E) -> Vec<E> {
        let mut batch = Vec::with_capacity(1 + self.receiver.len());
        batch.push(first);
        while let Ok(next) = self.receiver.try_recv() {
            batch.push(next);
        }
        batch
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::{AgentLog, CoreEvent, TerminalOutput};
    use futures::executor::block_on;

    fn output(data: &str) -> CoreEvent {
        CoreEvent::TerminalOutput(TerminalOutput {
            terminal: "t1".into(),
            data: data.into(),
        })
    }

    #[test]
    fn a_burst_comes_out_as_one_merged_batch() {
        let (emitter, receiver) = channel();
        for _ in 0..500 {
            emitter.emit(output("x"));
        }
        let batch = block_on(receiver.next_batch()).unwrap();
        assert_eq!(batch, [output(&"x".repeat(500))]);
        assert_eq!(receiver.backlog(), 0);
    }

    #[test]
    fn events_that_do_not_merge_keep_their_order() {
        let (emitter, receiver) = channel();
        emitter.emit(output("a"));
        emitter.emit(CoreEvent::AgentLog(AgentLog::new("alice", "line")));
        emitter.emit(output("b"));
        let batch = block_on(receiver.next_batch()).unwrap();
        assert_eq!(
            batch,
            [
                output("a"),
                CoreEvent::AgentLog(AgentLog::new("alice", "line")),
                output("b")
            ]
        );
    }

    #[test]
    fn next_batch_ends_when_every_emitter_is_gone() {
        let (emitter, receiver) = channel::<CoreEvent>();
        let clone = emitter.clone();
        drop(emitter);
        clone.emit(output("last"));
        drop(clone);
        assert_eq!(block_on(receiver.next_batch()), Some(vec![output("last")]));
        assert_eq!(block_on(receiver.next_batch()), None);
    }

    #[test]
    fn emitting_after_the_receiver_is_gone_is_silently_dropped() {
        let (emitter, receiver) = channel();
        drop(receiver);
        emitter.emit(output("nobody listens"));
    }

    #[test]
    fn events_from_another_thread_arrive() {
        let (emitter, receiver) = channel();
        let worker = std::thread::spawn(move || {
            for chunk in ["a", "b"] {
                emitter.emit(output(chunk));
            }
        });
        worker.join().unwrap();
        assert_eq!(block_on(receiver.next_batch()), Some(vec![output("ab")]));
    }

    #[test]
    fn try_batch_does_not_wait() {
        let (emitter, receiver) = channel();
        assert_eq!(receiver.try_batch(), []);
        emitter.emit(output("a"));
        emitter.emit(output("b"));
        assert_eq!(receiver.try_batch(), [output("ab")]);
        assert_eq!(receiver.try_batch(), []);
    }
}

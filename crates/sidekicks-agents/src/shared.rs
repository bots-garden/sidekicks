// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The part of the manager the leases and the log sinks share: the registry under its lock, the
//! wake-up of the waiters, and the emitter.

use std::pin::pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use sidekicks_events::{CoreEvent, Emitter};
use tokio::sync::Notify;
use tokio::time::Instant;

use crate::process::LogSink;
use crate::registry::Registry;

pub(crate) struct Shared<P> {
    registry: Mutex<Registry<P>>,
    /// Woken at each change a waiter may wait for: a start that ends, a release, the end of
    /// background work.
    changed: Notify,
    emitter: Arc<dyn Emitter<CoreEvent>>,
}

impl<P> Shared<P> {
    pub(crate) fn new(registry: Registry<P>, emitter: Arc<dyn Emitter<CoreEvent>>) -> Self {
        Self {
            registry: Mutex::new(registry),
            changed: Notify::new(),
            emitter,
        }
    }

    /// The registry. Never held across an `.await`; the events emitted under it keep their
    /// order (the emitter never blocks).
    pub(crate) fn lock(&self) -> MutexGuard<'_, Registry<P>> {
        self.registry.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn emitter(&self) -> &dyn Emitter<CoreEvent> {
        self.emitter.as_ref()
    }

    pub(crate) fn notify(&self) {
        self.changed.notify_waiters();
    }

    /// Waits until `done` holds for the registry.
    pub(crate) async fn wait_until(&self, done: impl Fn(&Registry<P>) -> bool) {
        loop {
            let mut notified = pin!(self.changed.notified());
            notified.as_mut().enable();
            if done(&self.lock()) {
                return;
            }
            notified.await;
        }
    }

    /// A user gave the agent `name` back.
    pub(crate) fn release(&self, name: &str, generation: u64) {
        if let Ok(slot) = self.lock().slot_mut(name) {
            slot.release(generation, Instant::now(), self.emitter());
        }
        self.notify();
    }

    /// Adds `line` to the log of `name`.
    pub(crate) fn log(&self, name: &str, line: String) {
        if let Ok(slot) = self.lock().slot_mut(name) {
            slot.log(line, self.emitter());
        }
    }
}

impl<P: Send + Sync + 'static> Shared<P> {
    /// Where the lines of `name` go. Holds the manager weakly: the sink lives in the agent's
    /// process, which the manager owns.
    pub(crate) fn sink(self: &Arc<Self>, name: &str) -> LogSink {
        let shared: Weak<Self> = Arc::downgrade(self);
        let name = name.to_owned();
        Arc::new(move |line| {
            if let Some(shared) = shared.upgrade() {
                shared.log(&name, line);
            }
        })
    }
}

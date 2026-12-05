// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The [`Emitter`] trait and the small emitters every application needs.

use std::marker::PhantomData;
use std::sync::Arc;

/// Sends an event towards the interface.
///
/// Domain crates depend on this trait only. Implementations must be cheap and must never block:
/// an agent reports from its own task, and a slow interface must not slow the agent down. An
/// event sent when nobody listens any more (the window is closing) is dropped silently.
///
/// Any `Fn(E)` closure is an emitter:
///
/// ```
/// use sidekicks_events::Emitter;
///
/// let print = |line: String| assert!(!line.is_empty());
/// print.emit("agent alice is ready".to_owned());
/// ```
pub trait Emitter<E>: Send + Sync {
    /// Sends `event`. Never blocks, never fails.
    fn emit(&self, event: E);
}

impl<E, F> Emitter<E> for F
where
    F: Fn(E) + Send + Sync,
{
    fn emit(&self, event: E) {
        self(event);
    }
}

impl<E, T> Emitter<E> for Arc<T>
where
    T: Emitter<E> + ?Sized,
{
    fn emit(&self, event: E) {
        self.as_ref().emit(event);
    }
}

/// An emitter that drops every event, for code that has nobody to tell.
///
/// ```
/// use sidekicks_events::{Discard, Emitter};
///
/// Discard.emit("nobody hears this");
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Discard;

impl<E> Emitter<E> for Discard {
    fn emit(&self, _event: E) {}
}

/// An emitter that converts each event before passing it on.
///
/// This is how a crate with its own event type reports into the application's bus: the
/// application wraps the crate's event in its own enum.
///
/// ```
/// use sidekicks_events::{Emitter, Mapped, Recorder};
/// use std::sync::Arc;
///
/// #[derive(Clone, Debug, PartialEq)]
/// enum AppEvent { Count(usize) }
///
/// let recorder = Arc::new(Recorder::new());
/// let lengths = Mapped::new(recorder.clone(), |text: &str| AppEvent::Count(text.len()));
/// lengths.emit("four");
/// assert_eq!(recorder.all(), [AppEvent::Count(4)]);
/// ```
pub struct Mapped<Inner, F, From> {
    inner: Inner,
    convert: F,
    from: PhantomData<fn(From)>,
}

impl<Inner, F, From> Mapped<Inner, F, From> {
    /// Wraps `inner`: every event goes through `convert` first.
    pub fn new(inner: Inner, convert: F) -> Self {
        Self {
            inner,
            convert,
            from: PhantomData,
        }
    }
}

impl<Inner, F, From, To> Emitter<From> for Mapped<Inner, F, From>
where
    Inner: Emitter<To>,
    F: Fn(From) -> To + Send + Sync,
{
    fn emit(&self, event: From) {
        self.inner.emit((self.convert)(event));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn a_closure_receives_every_event() {
        let seen = Mutex::new(Vec::new());
        let emitter = |event: u32| seen.lock().unwrap().push(event);
        emitter.emit(1);
        emitter.emit(2);
        assert_eq!(*seen.lock().unwrap(), [1, 2]);
    }

    #[test]
    fn an_emitter_behind_an_arc_and_a_trait_object_still_emits() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = seen.clone();
        let emitter: Arc<dyn Emitter<&str>> =
            Arc::new(move |event| sink.lock().unwrap().push(event));
        emitter.emit("shared");
        assert_eq!(*seen.lock().unwrap(), ["shared"]);
    }

    #[test]
    fn mapped_converts_before_passing_on() {
        let seen = Mutex::new(Vec::new());
        let inner = |event: String| seen.lock().unwrap().push(event);
        let mapped = Mapped::new(&inner, |n: u8| format!("#{n}"));
        mapped.emit(7);
        assert_eq!(*seen.lock().unwrap(), ["#7"]);
    }
}

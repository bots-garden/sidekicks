// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The one place where the domain meets zgui (ADR 0006, decision 2): a UI-thread task drains the
//! event bus and hands each batch to a function that writes signals.

use sidekicks_app::events::{Coalesce, EventReceiver};
use zgui::reactive::spawn_local;

/// Drains `receiver` on the UI thread: each time events are queued, `apply` gets them all at
/// once, adjacent events merged ([`EventReceiver::next_batch`]), and writes its signals in one
/// go. zgui then redraws once per frame, however fast the domain emits.
///
/// Call it inside the scope of the view that shows the events: the task belongs to that scope,
/// so unmounting the view stops it and drops the receiver, and what the domain emits afterwards
/// is dropped (`ChannelEmitter::is_closed` turns true).
///
/// ```no_run
/// use sidekicks_app::events::{channel, CoreEvent};
/// use sidekicks_ui::bridge::drain_events;
/// use zgui::prelude::*;
///
/// let (emitter, receiver) = channel::<CoreEvent>();
/// let states = RwSignal::new(0_usize);
/// drain_events(receiver, move |batch| states.update(|count| *count += batch.len()));
/// ```
pub fn drain_events<E, F>(receiver: EventReceiver<E>, mut apply: F)
where
    E: Coalesce + 'static,
    F: FnMut(Vec<E>) + 'static,
{
    // The task is owned by the current scope; its handle is not needed to stop it.
    let _task = spawn_local(async move {
        while let Some(batch) = receiver.next_batch().await {
            apply(batch);
        }
    });
}

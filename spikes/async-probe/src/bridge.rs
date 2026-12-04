//! The bridge: how events produced off the UI thread become signal writes on it. Three shapes.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use zgui::reactive::prelude::*;
use zgui::reactive::{RwSignal, background, spawn_local, spawn_stream, ui};

use crate::domain::{Event, SharedStats};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// A forwarding task calls `ui().post` once per event.
    PostPerEvent,
    /// `spawn_stream` on the UI thread, one signal write per event.
    StreamPerItem,
    /// A UI-thread task that takes what is queued and writes the signal once per wake.
    StreamBatched,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::PostPerEvent, Mode::StreamPerItem, Mode::StreamBatched];
}

/// What the interface shows: the text of the answer so far and a counter.
#[derive(Clone, Copy)]
pub struct Sink {
    pub text: RwSignal<String>,
    pub count: RwSignal<u64>,
}

/// Counts how many times a reactive view ran, to tell "one update per event" from "one per frame".
pub fn counted_view(
    sink: Sink,
    runs: Arc<AtomicU64>,
) -> impl Fn() -> String + Send + Sync + 'static {
    move || {
        runs.fetch_add(1, Ordering::Relaxed);
        format!(
            "{} events, {} bytes",
            sink.count.get(),
            sink.text.get().len()
        )
    }
}

/// Wires `rx` to `sink` in `mode`. Call on the UI thread, inside the window's scope.
pub fn attach(mode: Mode, rx: async_channel::Receiver<Event>, sink: Sink, stats: SharedStats) {
    let apply = move |ev: &Event, stats: &SharedStats| {
        stats.lock().unwrap().record(ev, Instant::now());
        sink.text.update(|t| t.push_str(ev.chunk));
        sink.count.update(|n| *n += 1);
    };
    match mode {
        Mode::PostPerEvent => {
            let ui = ui();
            // The forwarder runs off the UI thread; only `post` crosses.
            drop(background(async move {
                while let Ok(ev) = rx.recv().await {
                    let stats = stats.clone();
                    ui.post(move || apply(&ev, &stats));
                }
            }));
        }
        Mode::StreamPerItem => {
            std::mem::forget(spawn_stream(rx, move |ev| apply(&ev, &stats)));
        }
        Mode::StreamBatched => {
            std::mem::forget(spawn_local(async move {
                while let Ok(first) = rx.recv().await {
                    let mut batch = vec![first];
                    while let Ok(next) = rx.try_recv() {
                        batch.push(next);
                    }
                    stats.lock().unwrap().batches.push(batch.len());
                    let now = Instant::now();
                    let mut joined = String::new();
                    for ev in &batch {
                        stats.lock().unwrap().record(ev, now);
                        joined.push_str(ev.chunk);
                    }
                    sink.text.update(|t| t.push_str(&joined));
                    sink.count.update(|n| *n += batch.len() as u64);
                }
            }));
        }
    }
}

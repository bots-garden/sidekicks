//! Criterion 2 of #21: 500 events per second from a worker into a signal, and the UI keeps up.
//!
//! A tokio task produces; the test thread is the UI thread and runs a frame every 16.7 ms (60 Hz),
//! timing each one. At this layer a frame is the reactive flush (no style, layout or paint: that
//! needs a window, see `src/bin/window.rs`). Run with `--release -- --nocapture` for the table.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_probe::bridge::{Mode, Sink, attach, counted_view};
use async_probe::domain::{SharedStats, Stats, percentile, spawn_producer};
use zgui::prelude::*;
use zgui::reactive::RwSignal;
use zgui::view;
use zgui_testkit_view::Window;

struct Outcome {
    delivered: u64,
    out_of_order: u64,
    lat: Vec<Duration>,
    frames: Vec<Duration>,
    view_runs: u64,
    backlog_after: usize,
}

fn run(mode: Mode, rate: u32, seconds: u64) -> Outcome {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_time()
        .build()
        .unwrap();
    let window = Window::open();
    window.place(window.root, 0.0, 0.0, 1000.0, 1000.0);
    let stats: SharedStats = Arc::new(Mutex::new(Stats::default()));
    let runs = Arc::new(AtomicU64::new(0));
    let (tx, rx) = async_channel::unbounded();
    let rx_probe = rx.clone();
    let total = rate as u64 * seconds;

    let sink = window.scope.with(|| Sink {
        text: RwSignal::new(String::new()),
        count: RwSignal::new(0),
    });
    let label = counted_view(sink, runs.clone());
    let mut built = window.scope.with(|| {
        view! { column { {label} } }
            .into_view()
            .build(&mut window.cx.cx())
    });
    built.mount(&window.dom_handle, window.root, None);
    core::mem::forget(built);
    window.scope.with(|| attach(mode, rx, sink, stats.clone()));
    window.frame();
    runs.store(0, Ordering::Relaxed);

    let producer = spawn_producer(runtime.handle(), tx, rate, total);
    let mut frames = Vec::new();
    let started = Instant::now();
    let period = Duration::from_micros(16_667);
    let mut next = started;
    // Run until everything was produced and delivered, with a margin of one second.
    loop {
        let t = Instant::now();
        window.frame();
        frames.push(t.elapsed());
        let done = stats.lock().unwrap().latencies.len() as u64 >= total;
        if done || started.elapsed() > Duration::from_secs(seconds + 5) {
            break;
        }
        next += period;
        if let Some(wait) = next.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
    }
    let backlog_after = rx_probe.len();
    runtime.block_on(async { producer.abort() });
    let s = stats.lock().unwrap();
    let mut lat = s.latencies.clone();
    lat.sort();
    Outcome {
        delivered: lat.len() as u64,
        out_of_order: s.out_of_order,
        lat,
        frames,
        view_runs: runs.load(Ordering::Relaxed),
        backlog_after,
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

#[test]
fn streams_into_a_signal_without_loss_at_500_and_5000_events_per_second() {
    println!(
        "| bridge | rate | delivered | out of order | view runs | latency p50 / p99 / max | frame p50 / p99 / max | backlog |"
    );
    println!("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for rate in [500u32, 5000] {
        for mode in Mode::ALL {
            let o = run(mode, rate, 3);
            let mut frames = o.frames.clone();
            frames.sort();
            println!(
                "| {:?} | {}/s | {} of {} | {} | {} | {:.1} / {:.1} / {:.1} ms | {:.3} / {:.3} / {:.3} ms | {} |",
                mode,
                rate,
                o.delivered,
                rate as u64 * 3,
                o.out_of_order,
                o.view_runs,
                ms(percentile(&o.lat, 0.5)),
                ms(percentile(&o.lat, 0.99)),
                ms(*o.lat.last().unwrap()),
                ms(percentile(&frames, 0.5)),
                ms(percentile(&frames, 0.99)),
                ms(*frames.last().unwrap()),
                o.backlog_after,
            );
            assert_eq!(o.delivered, rate as u64 * 3, "{mode:?} lost events");
            assert_eq!(o.out_of_order, 0, "{mode:?} reordered events");
        }
    }
}

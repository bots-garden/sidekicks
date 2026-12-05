//! Cancellation across the bridge: when the view that shows a stream goes away, its UI task is
//! cancelled and drops the receiver, so the producer finds the channel closed and stops. Nothing
//! in the domain needs to know about windows.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_probe::bridge::{Mode, Sink, attach};
use async_probe::domain::{SharedStats, Stats, spawn_producer};
use zgui::reactive::RwSignal;
use zgui_testkit_view::Window;

#[test]
fn unmounting_the_view_stops_the_producer() {
    for mode in [Mode::StreamPerItem, Mode::StreamBatched] {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_time()
            .build()
            .unwrap();
        let window = Window::open();
        let stats: SharedStats = Arc::new(Mutex::new(Stats::default()));
        let (tx, rx) = async_channel::unbounded();
        let sink = window.scope.with(|| Sink {
            text: RwSignal::new(String::new()),
            count: RwSignal::new(0),
        });
        window.scope.with(|| attach(mode, rx, sink, stats.clone()));
        let producer = spawn_producer(runtime.handle(), tx, 500, u64::MAX);
        for _ in 0..30 {
            window.frame();
            std::thread::sleep(Duration::from_millis(16));
        }
        assert!(!producer.is_finished());
        assert!(!stats.lock().unwrap().latencies.is_empty());

        window.scope.unmount();
        // The producer's next send fails and it returns: no leak, no growing queue.
        let started = std::time::Instant::now();
        while !producer.is_finished() {
            assert!(
                started.elapsed() < Duration::from_secs(2),
                "{mode:?}: producer still running"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

//! A real window for issue #21, to run on the Mac (a window cannot open in the sandbox).
//!
//! * A tokio runtime owned by `main`, handed to zgui with `install_handle`.
//! * A producer emits `RATE` events per second (default 500) into a channel; the UI drains it
//!   once per wake (the "batched" bridge of the ADR) into a growing text and a counter.
//! * The HUD shows events received, how many times the text view ran, and the latency from
//!   production to the signal write (it excludes layout and paint: watch the window for those).
//! * **Close the window** to see the shutdown order: the first close request is vetoed, three
//!   fake agents are stopped (one hangs and is killed, one has a slow `afterStop`), the log is
//!   shown, then the application quits by itself.
//!
//! `RATE=5000 cargo run --release` for ten times the load.

use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_probe::domain::{Event, Log, Proc, shutdown, spawn_producer};
use zgui::prelude::*;
use zgui::reactive::{background, spawn_local};

struct Fake {
    name: &'static str,
    stop_after: Option<Duration>,
    after_stop_takes: Option<Duration>,
    log: Log,
    clock: tokio::time::Instant,
}

impl Fake {
    fn note(&self, what: &str) {
        self.log
            .lock()
            .unwrap()
            .push((self.clock.elapsed(), format!("{}: {what}", self.name)));
    }
}

async fn wait(d: Option<Duration>) {
    match d {
        Some(d) => tokio::time::sleep(d).await,
        None => std::future::pending().await,
    }
}

impl Proc for Fake {
    fn name(&self) -> &str {
        self.name
    }
    async fn cancel_turn(&self) {}
    async fn stop(&self) {
        wait(self.stop_after).await;
        self.note("process ended");
    }
    fn kill(&self) {
        self.note("killed");
    }
    async fn after_stop(&self) {
        wait(self.after_stop_takes).await;
        self.note("afterStop finished");
    }
}

#[component]
fn Hud(rx: async_channel::Receiver<Event>) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let count = RwSignal::new(0u64);
    let runs = RwSignal::new(0u64);
    let lat = RwSignal::new((0f64, 0f64)); // p99, max in ms over the last second
    let quit_log = RwSignal::new(Vec::<String>::new());
    let window_lat: Rc<std::cell::RefCell<Vec<Duration>>> = Rc::default();

    let sink_lat = window_lat.clone();
    std::mem::forget(spawn_local(async move {
        while let Ok(first) = rx.recv().await {
            let mut batch = vec![first];
            while let Ok(next) = rx.try_recv() {
                batch.push(next);
            }
            let now = Instant::now();
            let mut joined = String::new();
            for ev in &batch {
                sink_lat.borrow_mut().push(now.duration_since(ev.at));
                joined.push_str(ev.chunk);
            }
            text.update(|t| {
                t.push_str(&joined);
                if t.len() > 20_000 {
                    t.drain(..t.len() - 20_000);
                }
            });
            count.update(|n| *n += batch.len() as u64);
        }
    }));
    let tick = window_lat.clone();
    let _every_second = RwSignal::new_local(set_interval(Duration::from_secs(1), move || {
        let mut v = tick.borrow_mut();
        v.sort();
        if let Some(max) = v.last() {
            let p99 = v[((v.len() - 1) as f64 * 0.99).round() as usize];
            lat.set((p99.as_secs_f64() * 1e3, max.as_secs_f64() * 1e3));
        }
        v.clear();
    }));

    // Shutdown: veto the first close request, stop the agents off the UI thread, then quit.
    let stopping = Rc::new(Cell::new(false));
    let guard = on_close_request(move || {
        if stopping.get() {
            return CloseResponse::Veto; // already on its way out
        }
        stopping.set(true);
        quit_log.set(vec!["stopping agents…".into()]);
        let windows = use_windows();
        std::mem::forget(spawn_local(async move {
            let lines = background(async {
                let clock = tokio::time::Instant::now();
                let log: Log = Arc::new(Mutex::new(Vec::new()));
                let mk = |name, stop_after, after_stop_takes| {
                    Arc::new(Fake {
                        name,
                        stop_after,
                        after_stop_takes,
                        log: log.clone(),
                        clock,
                    })
                };
                let agents = vec![
                    mk(
                        "good",
                        Some(Duration::from_secs(1)),
                        Some(Duration::from_secs(1)),
                    ),
                    mk("hung", None, Some(Duration::from_secs(1))),
                    mk("slow-afterStop", Some(Duration::from_secs(1)), None),
                ];
                // The real values are 30 s for afterStop; shortened so the demo ends.
                shutdown(
                    &agents,
                    Duration::from_secs(3),
                    Duration::from_secs(5),
                    &log,
                    clock,
                )
                .await;
                let mut lines: Vec<String> = log
                    .lock()
                    .unwrap()
                    .iter()
                    .map(|(t, e)| format!("{:>5.1}s  {e}", t.as_secs_f64()))
                    .collect();
                lines.push(format!(
                    "{:>5.1}s  all stopped, quitting",
                    clock.elapsed().as_secs_f64()
                ));
                lines
            })
            .await;
            quit_log.set(lines);
            windows.quit();
        }));
        CloseResponse::Veto
    });
    std::mem::forget(guard);

    view! {
        column(class = "hud") {
            column(class = "title") { "Sidekicks — async probe (#21)" }
            column { {move || format!("events received: {}   view runs: {}   latency p99 / max over the last second: {:.1} / {:.1} ms",
                count.get(), { runs.update(|n| *n += 1); runs.get_untracked() }, lat.get().0, lat.get().1)} }
            column(class = "stream") { {move || text.get()} }
            column(class = "quit") { {move || quit_log.get().join("\n")} }
        }
    }
}

const STYLE: &str = css!(
    ".hud { gap: 8px; padding: 12px; height: 100%; background: #1e1e1e; color: #e6e6e6; }
     .title { font-weight: 700; }
     .stream { flex: 1; min-height: 0; overflow: hidden; }
     .quit { white-space: pre; font-family: monospace; }"
);

fn main() -> Result<(), zgui::Error> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime");
    // Our runtime, not `install()`'s: the guard of `install` would drop it with
    // `shutdown_background`, abandoning agents still being stopped.
    let _background = zgui::tokio::install_handle(runtime.handle().clone()).expect("installs once");
    let rate: u32 = std::env::var("RATE")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(500);
    let (tx, rx) = async_channel::unbounded();
    let _producer = spawn_producer(runtime.handle(), tx, rate, u64::MAX);
    app()
        .with_title("Sidekicks — async probe")
        .with_stylesheet(STYLE)
        .run(move || view! { Hud(rx = rx.clone()) })
}

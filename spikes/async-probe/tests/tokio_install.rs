//! The application owns a tokio runtime and hands zgui a handle to it (`install_handle`), so its
//! own graceful shutdown runs before the runtime goes away (`install()` would drop it with
//! `shutdown_background`, abandoning whatever is in flight).
//!
//! Each file of `tests/` is its own process, so installing the spawner here does not leak into the
//! tests that use zgui's default pool.

use std::time::{Duration, Instant};

use acp_probe::{Scenario, run};
use zgui::reactive::prelude::*;
use zgui::reactive::{RwSignal, background, spawn_local};
use zgui_testkit_view::Window;

fn pump(window: &Window, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        window.frame();
        assert!(started.elapsed() < Duration::from_secs(20), "timed out");
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn ui_tasks_and_background_work_can_use_tokio_time_and_the_acp_client() {
    let window = Window::open();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let guard = zgui::tokio::install_handle(runtime.handle().clone()).expect("installs once");

    let slept: RwSignal<Option<Duration>> = window.scope.with(|| RwSignal::new(None));
    let bg: RwSignal<Option<u32>> = window.scope.with(|| RwSignal::new(None));
    let acp: RwSignal<Option<String>> = window.scope.with(|| RwSignal::new(None));
    let fake = format!(
        "{}/../acp-probe/target/debug/fake_agent",
        env!("CARGO_MANIFEST_DIR")
    );

    window.scope.with(|| {
        // 1. A UI-thread task awaiting a tokio timer directly.
        std::mem::forget(spawn_local(async move {
            let t = Instant::now();
            tokio::time::sleep(Duration::from_millis(50)).await;
            slept.set(Some(t.elapsed()));
        }));
        // 2. Background work that needs a runtime context.
        std::mem::forget(spawn_local(async move {
            let v = background(async {
                tokio::time::sleep(Duration::from_millis(20)).await;
                42
            })
            .await;
            bg.set(Some(v));
        }));
        // 3. The ACP client in the background, on the same runtime.
        std::mem::forget(spawn_local(async move {
            let report = background(async move {
                run(&fake, Scenario::Smoke("hello".into()))
                    .await
                    .expect("completes")
            })
            .await;
            acp.set(Some(report.text()));
        }));
    });
    pump(&window, || {
        slept.get().is_some() && bg.get().is_some() && acp.get().is_some()
    });
    assert!(slept.get().unwrap() >= Duration::from_millis(50));
    assert_eq!(bg.get(), Some(42));
    assert!(acp.get().unwrap().starts_with("Hello world"));

    // The guard made from a handle owns nothing: dropping it shuts nothing down.
    drop(guard);
    assert_eq!(runtime.block_on(async { 1 + 1 }), 2);
}

/// What the choice of tokio costs the domain: its timers need a runtime context. This is the
/// reason a domain crate that uses `tokio::time` cannot be driven by a bare `block_on`.
#[test]
fn tokio_time_panics_without_a_runtime() {
    let outcome = std::panic::catch_unwind(|| {
        futures::executor::block_on(tokio::time::sleep(Duration::from_millis(1)));
    });
    assert!(
        outcome.is_err(),
        "tokio::time::sleep needs a runtime context"
    );
}

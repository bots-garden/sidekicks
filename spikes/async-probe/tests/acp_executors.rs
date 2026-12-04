//! Does an ACP client (the `agent-client-protocol` crate, as used in spike #19) need tokio?
//!
//! The same `Scenario::Smoke` (initialize, session/new, one prompt with streamed chunks) against
//! the fake agent, run on three executors. Only the tokio one has a tokio runtime context.

use std::time::Duration;

use acp_probe::{Report, Scenario, run};
use zgui::reactive::prelude::*;
use zgui::reactive::{RwSignal, background, spawn_local};
use zgui_testkit_view::Window;

fn fake() -> String {
    std::env::var("FAKE_AGENT").unwrap_or_else(|_| {
        format!(
            "{}/../acp-probe/target/debug/fake_agent",
            env!("CARGO_MANIFEST_DIR")
        )
    })
}

fn check(report: &Report) {
    assert_eq!(report.protocol_version, 1);
    assert!(
        report.text().starts_with("Hello world"),
        "got {:?}",
        report.text()
    );
    assert_eq!(report.stop_reason.as_deref(), Some("EndTurn"));
}

#[test]
fn on_futures_block_on_with_no_runtime_at_all() {
    let report = futures::executor::block_on(run(&fake(), Scenario::Smoke("hello".into())))
        .expect("the scenario completes");
    check(&report);
}

#[test]
fn on_a_tokio_multi_thread_runtime() {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let report = rt
        .block_on(run(&fake(), Scenario::Smoke("hello".into())))
        .expect("the scenario completes");
    check(&report);
}

/// zgui's default background pool (4 threads, no reactor): `background(...)` from a UI task.
#[test]
fn on_zguis_default_background_pool() {
    let window = Window::open();
    let result: RwSignal<Option<Report>> = window.scope.with(|| RwSignal::new(None));
    let command = fake();
    window.scope.with(|| {
        std::mem::forget(spawn_local(async move {
            let report = background(async move {
                run(&command, Scenario::Smoke("hello".into()))
                    .await
                    .expect("completes")
            })
            .await;
            result.set(Some(report));
        }));
    });
    let started = std::time::Instant::now();
    while result.with(|r| r.is_none()) {
        window.frame();
        assert!(started.elapsed() < Duration::from_secs(20), "timed out");
        std::thread::sleep(Duration::from_millis(5));
    }
    check(&result.get().unwrap());
}

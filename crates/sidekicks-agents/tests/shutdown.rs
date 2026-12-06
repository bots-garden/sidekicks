// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The quit order of ADR 0006 on a paused clock: refuse new uses, cancel turns, stop the agents
//! (killed after the grace period), then each `afterStop`, bounded.

mod common;

use std::time::Duration;

use common::{Behaviour, FakeLauncher, agent, limit, manager, timed, with_after_stop};
use sidekicks_acp::SessionId;
use sidekicks_agents::{ManagerError, Options};
use sidekicks_events::AgentStatus;
use tokio::time::Instant;

fn slow(stop: Duration, after_stop: Duration) -> Behaviour {
    Behaviour {
        stop,
        after_stop,
        ..Behaviour::default()
    }
}

#[tokio::test(start_paused = true)]
async fn turns_are_cancelled_then_agents_stopped_then_after_stop_runs() {
    let launcher = FakeLauncher::new()
        .behave("good", slow(Duration::from_secs(1), Duration::from_secs(2)))
        .behave("hung", slow(Duration::MAX, Duration::from_secs(1)));
    let agents = [
        with_after_stop(agent("good")),
        with_after_stop(agent("hung")),
    ];
    let (manager, _recorder, journal) = manager(&agents, limit(2), launcher);

    let good = manager.acquire("good").await.unwrap();
    let turn = good.turn(SessionId("s1".into()));
    manager.start("hung").await.unwrap();
    let conversation = tokio::spawn(async move {
        // The conversation ends its turn 1 s after the cancel.
        tokio::time::sleep(Duration::from_secs(1)).await;
        drop(turn);
        drop(good);
    });

    let began = Instant::now();
    manager.shutdown().await;
    conversation.await.unwrap();
    assert_eq!(
        timed(&journal)[4..],
        [
            "0s good cancel s1",
            "2s good stopped",
            "2s good afterStop",
            "4s good afterStop done",
            "6s hung killed",
            "6s hung afterStop",
            "7s hung afterStop done",
        ]
    );
    assert_eq!(began.elapsed(), Duration::from_secs(7));
    assert!(
        manager
            .agents()
            .iter()
            .all(|view| view.status == AgentStatus::Stopped)
    );
    assert_eq!(
        manager.acquire("good").await.err(),
        Some(ManagerError::ShuttingDown)
    );
}

#[tokio::test(start_paused = true)]
async fn the_worst_case_lasts_two_grace_periods_and_the_after_stop_timeout() {
    let launcher = FakeLauncher::new().behave("hung", slow(Duration::MAX, Duration::MAX));
    let (manager, _recorder, journal) =
        manager(&[with_after_stop(agent("hung"))], limit(2), launcher);
    let lease = manager.acquire("hung").await.unwrap();
    let _turn = lease.turn(SessionId("s1".into())); // never ends

    let began = Instant::now();
    manager.shutdown().await;
    assert_eq!(began.elapsed(), Duration::from_secs(5 + 5 + 30));
    let journal = timed(&journal);
    assert!(
        journal.contains(&"10s hung killed".to_owned()),
        "{journal:?}"
    );
    assert!(
        journal.contains(&"40s hung afterStop cut".to_owned()),
        "{journal:?}"
    );
    assert!(
        manager
            .logs("hung")
            .unwrap()
            .iter()
            .any(|line| line.contains("its time limit")),
    );
    drop(lease);
}

#[tokio::test(start_paused = true)]
async fn the_shutdown_waits_for_an_after_stop_started_by_an_eviction() {
    let launcher =
        FakeLauncher::new().behave("alice", slow(Duration::ZERO, Duration::from_secs(20)));
    let agents = [with_after_stop(agent("alice")), agent("bob")];
    let options = Options {
        max_running_agents: 1,
        ..Options::default()
    };
    let (manager, _recorder, journal) = manager(&agents, options, launcher);
    manager.start("alice").await.unwrap();
    manager.start("bob").await.unwrap(); // evicts alice; her afterStop runs in the background

    let began = Instant::now();
    manager.shutdown().await;
    assert!(
        began.elapsed() >= Duration::from_secs(19),
        "{:?}",
        began.elapsed()
    );
    assert!(timed(&journal).contains(&"20s alice afterStop done".to_owned()));
}

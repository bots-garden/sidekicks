// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! A new configuration taken into account while agents run (`Manager::reconfigure`), and every
//! agent stopped at once when another configuration is opened (`Manager::stop_all`).

mod common;

use std::time::Duration;

use common::{
    Behaviour, FakeLauncher, agent, agent_with, entries, limit, manager, settle, states, statuses,
    with_after_stop,
};
use sidekicks_config::RuntimeKind;
use sidekicks_events::AgentStatus;

fn stopped(names: &[&str]) -> Vec<(String, AgentStatus)> {
    names
        .iter()
        .map(|name| ((*name).to_owned(), AgentStatus::Stopped))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_new_agent_is_added_stopped_and_a_removed_one_is_stopped_and_forgotten() {
    let bob = with_after_stop(agent("bob"));
    let (manager, recorder, journal) =
        manager(&[agent("alice"), bob], limit(2), FakeLauncher::new());
    manager.start("bob").await.unwrap();

    manager.reconfigure(&[agent("carol"), agent("alice")], limit(2));
    assert_eq!(statuses(&manager), stopped(&["carol", "alice"]));
    settle().await;
    assert_eq!(
        entries(&journal),
        [
            "bob launch",
            "bob ready",
            "bob stopped",
            "bob afterStop",
            "bob afterStop done"
        ]
    );
    assert!(states(&recorder).contains(&"carol Stopped".to_owned()));
    assert!(manager.acquire("bob").await.is_err(), "bob is forgotten");
    manager.shutdown().await;
}

#[tokio::test(start_paused = true)]
async fn a_running_agent_keeps_its_process_until_it_is_restarted() {
    let (manager, _recorder, journal) = manager(&[agent("alice")], limit(2), FakeLauncher::new());
    manager.start("alice").await.unwrap();
    let mut changed = agent("alice");
    changed.args = vec!["--new".to_owned()];

    manager.reconfigure(&[changed], limit(2));
    settle().await;
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Ready);
    assert_eq!(entries(&journal), ["alice launch", "alice ready"]);
    manager.restart("alice").await.unwrap();
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Ready);
    manager.shutdown().await;
}

#[tokio::test(start_paused = true)]
async fn the_new_limit_and_runtimes_apply() {
    let (manager, _recorder, _journal) = manager(
        &[agent("alice"), agent("bob")],
        limit(2),
        FakeLauncher::new(),
    );
    manager.reconfigure(
        &[agent("alice"), agent_with("bob", RuntimeKind::Local)],
        limit(1),
    );
    assert_eq!(statuses(&manager)[1].1, AgentStatus::Error);
    assert!(manager.start("bob").await.is_err(), "local runtime");

    manager.reconfigure(&[agent("alice"), agent("bob")], limit(1));
    assert_eq!(statuses(&manager)[1].1, AgentStatus::Stopped);
    manager.start("alice").await.unwrap();
    manager.start("bob").await.unwrap();
    assert_eq!(
        statuses(&manager),
        [
            ("alice".to_owned(), AgentStatus::Stopped),
            ("bob".to_owned(), AgentStatus::Ready),
        ],
        "the limit of one evicted alice"
    );
    manager.shutdown().await;
}

#[tokio::test(start_paused = true)]
async fn an_agent_removed_while_starting_is_stopped_once_started() {
    let launcher = FakeLauncher::new().behave(
        "alice",
        Behaviour {
            start: Duration::from_secs(3),
            ..Behaviour::default()
        },
    );
    let (manager, _recorder, journal) = manager(&[agent("alice")], limit(2), launcher);
    let starting = tokio::spawn({
        let manager = manager.clone();
        async move { manager.start("alice").await }
    });
    settle().await;
    manager.reconfigure(&[], limit(2));
    assert_eq!(manager.agents().len(), 0);
    assert!(starting.await.unwrap().is_err());
    settle().await;
    assert_eq!(
        entries(&journal),
        ["alice launch", "alice ready", "alice stopped"]
    );
    assert!(manager.acquire("alice").await.is_err());
    manager.shutdown().await;
}

#[tokio::test(start_paused = true)]
async fn stop_all_stops_every_agent_even_busy_and_they_start_again() {
    let (manager, _recorder, journal) = manager(
        &[agent("alice"), with_after_stop(agent("bob"))],
        limit(2),
        FakeLauncher::new(),
    );
    let lease = manager.acquire("alice").await.unwrap();
    manager.start("bob").await.unwrap();

    manager.stop_all();
    assert_eq!(statuses(&manager), stopped(&["alice", "bob"]));
    drop(lease);
    settle().await;
    let ended = entries(&journal);
    for entry in ["alice stopped", "bob stopped", "bob afterStop done"] {
        assert!(ended.contains(&entry.to_owned()), "{ended:?}");
    }

    manager.start("alice").await.unwrap();
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Ready);
    manager.shutdown().await;
}

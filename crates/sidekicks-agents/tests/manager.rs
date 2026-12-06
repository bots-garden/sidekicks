// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The manager with fake agents on a paused clock: lazy start, states, the limit and its
//! eviction, unsupported runtimes, logs, crashes and idle stop.

mod common;

use std::time::Duration;

use common::{
    Behaviour, FakeLauncher, agent, agent_with, entries, limit, log_events, manager, settle,
    states, statuses, with_after_stop,
};
use sidekicks_acp::AgentError;
use sidekicks_agents::{ManagerError, Options};
use sidekicks_config::{Language, RuntimeKind};
use sidekicks_events::AgentStatus;
use tokio::time::{advance, sleep};

#[tokio::test(start_paused = true)]
async fn an_agent_starts_on_first_use_only_and_is_busy_while_leased() {
    let (manager, recorder, journal) = manager(&[agent("alice")], limit(2), FakeLauncher::new());
    assert_eq!(
        statuses(&manager),
        [("alice".to_owned(), AgentStatus::Stopped)]
    );
    assert!(
        entries(&journal).is_empty(),
        "nothing starts before it is needed"
    );

    let lease = manager.acquire("alice").await.unwrap();
    assert_eq!(lease.agent(), "alice");
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Busy);
    let second = manager.acquire("alice").await.unwrap();
    drop(lease);
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Busy, "one user left");
    drop(second);
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Ready);

    assert_eq!(entries(&journal), ["alice launch", "alice ready"]);
    assert_eq!(
        states(&recorder),
        ["alice Starting", "alice Busy", "alice Ready"]
    );
}

#[tokio::test(start_paused = true)]
async fn users_waiting_for_a_start_share_it() {
    let launcher = FakeLauncher::new().behave(
        "alice",
        Behaviour {
            start: Duration::from_secs(3),
            ..Behaviour::default()
        },
    );
    let (manager, _recorder, journal) = manager(&[agent("alice")], limit(2), launcher);
    let (first, second) = tokio::join!(manager.acquire("alice"), manager.acquire("alice"));
    assert!(first.is_ok() && second.is_ok());
    assert_eq!(entries(&journal), ["alice launch", "alice ready"]);
}

#[tokio::test(start_paused = true)]
async fn at_the_limit_the_least_recently_used_idle_agent_is_stopped() {
    let agents = [agent("alice"), agent("bob"), agent("carol")];
    let (manager, _recorder, journal) = manager(&agents, limit(2), FakeLauncher::new());
    drop(manager.acquire("alice").await.unwrap());
    sleep(Duration::from_secs(10)).await;
    drop(manager.acquire("bob").await.unwrap());

    let carol = manager.acquire("carol").await.unwrap();
    assert_eq!(
        statuses(&manager),
        [
            ("alice".to_owned(), AgentStatus::Stopped),
            ("bob".to_owned(), AgentStatus::Ready),
            ("carol".to_owned(), AgentStatus::Busy),
        ]
    );
    assert!(entries(&journal).contains(&"alice stopped".to_owned()));
    drop(carol);
}

#[tokio::test(start_paused = true)]
async fn using_an_agent_makes_it_the_most_recently_used() {
    let agents = [agent("alice"), agent("bob"), agent("carol")];
    let (manager, _recorder, _journal) = manager(&agents, limit(2), FakeLauncher::new());
    drop(manager.acquire("alice").await.unwrap());
    sleep(Duration::from_secs(10)).await;
    drop(manager.acquire("bob").await.unwrap());
    sleep(Duration::from_secs(10)).await;
    drop(manager.acquire("alice").await.unwrap());

    drop(manager.acquire("carol").await.unwrap());
    assert_eq!(
        statuses(&manager)[1],
        ("bob".to_owned(), AgentStatus::Stopped)
    );
    assert_eq!(
        statuses(&manager)[0],
        ("alice".to_owned(), AgentStatus::Ready)
    );
}

#[tokio::test(start_paused = true)]
async fn the_start_is_refused_only_when_every_running_agent_is_busy() {
    let agents = [agent("alice"), agent("bob"), agent("carol")];
    let (manager, _recorder, journal) = manager(&agents, limit(2), FakeLauncher::new());
    let alice = manager.acquire("alice").await.unwrap();
    let bob = manager.acquire("bob").await.unwrap();

    let refused = manager.acquire("carol").await.err().unwrap();
    assert_eq!(
        refused,
        ManagerError::LimitReached {
            busy: vec!["alice".into(), "bob".into()],
            limit: 2
        }
    );
    assert_eq!(statuses(&manager)[2].1, AgentStatus::Stopped);
    assert!(
        !entries(&journal)
            .iter()
            .any(|entry| entry.ends_with("stopped"))
    );

    drop(bob);
    assert!(manager.acquire("carol").await.is_ok(), "bob is idle now");
    drop(alice);
}

#[tokio::test(start_paused = true)]
async fn an_unsupported_runtime_is_never_started_and_says_why_in_english() {
    let agents = [
        agent_with("old", RuntimeKind::Local),
        agent_with("boxed", RuntimeKind::Container),
    ];
    let (manager, _recorder, journal) = manager(&agents, limit(2), FakeLauncher::new());
    for view in manager.agents() {
        assert_eq!(view.status, AgentStatus::Error);
        let message = view.error.unwrap();
        assert!(
            message.contains("only agents in Docker sandboxes are supported"),
            "{message}"
        );
        assert!(message.contains(view.runtime.as_str()), "{message}");
    }
    let error = manager.acquire("old").await.err().unwrap();
    assert!(matches!(error, ManagerError::Unsupported { .. }));
    assert!(manager.start("boxed").await.is_err());
    assert!(entries(&journal).is_empty(), "never launched");
    assert_eq!(statuses(&manager).len(), 2, "kept in the list");
}

#[tokio::test(start_paused = true)]
async fn the_unsupported_message_follows_the_interface_language() {
    let options = Options {
        language: Language::Fr,
        ..Options::default()
    };
    let (manager, _recorder, _journal) = manager(
        &[agent_with("old", RuntimeKind::Local)],
        options,
        FakeLauncher::new(),
    );
    let message = manager.agents()[0].error.clone().unwrap();
    assert!(
        message.contains("seuls les agents dans des sandboxes Docker sont pris en charge"),
        "{message}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_failed_start_is_an_error_state_and_can_be_retried() {
    let launcher = FakeLauncher::new().behave(
        "alice",
        Behaviour {
            fail: Some("the sandbox does not exist".into()),
            ..Behaviour::default()
        },
    );
    let (manager, recorder, _journal) = manager(&[agent("alice")], limit(2), launcher);
    let error = manager.acquire("alice").await.err().unwrap();
    assert!(
        error.to_string().contains("the sandbox does not exist"),
        "{error}"
    );
    let view = &manager.agents()[0];
    assert_eq!(view.status, AgentStatus::Error);
    assert!(
        view.error
            .as_deref()
            .unwrap()
            .contains("the sandbox does not exist")
    );

    let _ = manager.acquire("alice").await;
    assert_eq!(
        states(&recorder),
        [
            "alice Starting",
            "alice Error",
            "alice Starting",
            "alice Error"
        ],
        "error -> starting on a new attempt"
    );
}

#[tokio::test(start_paused = true)]
async fn a_start_that_never_answers_fails_after_thirty_seconds() {
    let launcher = FakeLauncher::new().behave(
        "alice",
        Behaviour {
            start: Duration::MAX,
            ..Behaviour::default()
        },
    );
    let (manager, _recorder, _journal) = manager(&[agent("alice")], limit(2), launcher);
    let started = tokio::time::Instant::now();
    let error = manager.acquire("alice").await.err().unwrap();
    assert_eq!(started.elapsed(), Duration::from_secs(30));
    assert!(error.to_string().contains("30 seconds"), "{error}");
}

#[tokio::test(start_paused = true)]
async fn a_stop_during_the_start_stops_the_agent_once_the_start_ends() {
    let launcher = FakeLauncher::new().behave(
        "alice",
        Behaviour {
            start: Duration::from_secs(2),
            ..Behaviour::default()
        },
    );
    let (manager, _recorder, journal) = manager(&[agent("alice")], limit(2), launcher);
    let starting = manager.clone();
    let start = tokio::spawn(async move { starting.acquire("alice").await.map(drop) });
    settle().await;
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Starting);
    manager.stop("alice").await.unwrap();
    assert_eq!(
        statuses(&manager)[0].1,
        AgentStatus::Starting,
        "until the start ends"
    );

    let result = start.await.unwrap();
    assert_eq!(
        result,
        Err(ManagerError::StoppedWhileStarting {
            agent: "alice".into()
        })
    );
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Stopped);
    assert!(entries(&journal).contains(&"alice stopped".to_owned()));
}

#[tokio::test(start_paused = true)]
async fn a_crash_is_an_error_state_followed_by_after_stop() {
    let launcher = FakeLauncher::new();
    let crasher = launcher.crasher();
    let (manager, _recorder, journal) =
        manager(&[with_after_stop(agent("alice"))], limit(2), launcher);
    let lease = manager.acquire("alice").await.unwrap();

    let sender = crasher.lock().unwrap().remove("alice").unwrap();
    sender.send("exit status: 3".into()).unwrap();
    settle().await;
    let view = &manager.agents()[0];
    assert_eq!(view.status, AgentStatus::Error);
    assert_eq!(view.error.as_deref(), Some("exit status: 3"));
    assert!(entries(&journal).contains(&"alice afterStop done".to_owned()));

    drop(lease); // a late release changes nothing
    assert_eq!(manager.agents()[0].status, AgentStatus::Error);
}

#[tokio::test(start_paused = true)]
async fn a_conversation_that_finds_the_agent_stopped_reports_it() {
    let (manager, recorder, journal) = manager(
        &[with_after_stop(agent("alice"))],
        limit(2),
        FakeLauncher::new(),
    );
    let lease = manager.acquire("alice").await.unwrap();

    // The agent's own error is an answer: the agent stays.
    lease.report(&AgentError::Agent {
        message: "exceeded maximum tool call iterations".into(),
    });
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Busy);

    let exited = AgentError::Exited {
        detail: "Process exited with exit status: 3".into(),
    };
    lease.report(&exited);
    settle().await;
    let view = &manager.agents()[0];
    assert_eq!(view.status, AgentStatus::Error);
    assert_eq!(view.error.as_deref(), Some(exited.to_string().as_str()));
    assert_eq!(
        states(&recorder),
        ["alice Starting", "alice Busy", "alice Error"]
    );
    assert!(entries(&journal).contains(&"alice afterStop done".to_owned()));

    lease.report(&exited); // reported twice: nothing more
    drop(lease);
    settle().await;
    assert_eq!(states(&recorder).len(), 3);
    assert_eq!(
        entries(&journal)
            .iter()
            .filter(|entry| entry.ends_with("afterStop done"))
            .count(),
        1
    );
}

#[tokio::test(start_paused = true)]
async fn an_idle_agent_is_stopped_after_stop_idle_agents_after() {
    let options = Options {
        stop_idle_agents_after: Duration::from_mins(10),
        ..Options::default()
    };
    let (manager, _recorder, _journal) = manager(&[agent("alice")], options, FakeLauncher::new());
    let sweeper = manager.clone();
    tokio::spawn(async move { sweeper.run_idle_stop().await });

    drop(manager.acquire("alice").await.unwrap());
    advance(Duration::from_mins(9)).await;
    drop(manager.acquire("alice").await.unwrap()); // used again: the countdown restarts
    sleep(Duration::from_mins(9)).await;
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Ready);
    sleep(Duration::from_mins(2)).await;
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Stopped);
}

#[tokio::test(start_paused = true)]
async fn a_busy_agent_is_never_stopped_for_idleness() {
    let options = Options {
        stop_idle_agents_after: Duration::from_mins(1),
        ..Options::default()
    };
    let (manager, _recorder, _journal) = manager(&[agent("alice")], options, FakeLauncher::new());
    let lease = manager.acquire("alice").await.unwrap();
    sleep(Duration::from_mins(5)).await;
    assert_eq!(manager.stop_idle().await, Vec::<String>::new());
    drop(lease);
    sleep(Duration::from_mins(1)).await;
    assert_eq!(manager.stop_idle().await, ["alice"]);
}

#[tokio::test(start_paused = true)]
async fn zero_never_stops_an_idle_agent() {
    let options = Options {
        stop_idle_agents_after: Duration::ZERO,
        ..Options::default()
    };
    let (manager, _recorder, _journal) = manager(&[agent("alice")], options, FakeLauncher::new());
    drop(manager.acquire("alice").await.unwrap());
    sleep(Duration::from_hours(24)).await;
    assert_eq!(manager.stop_idle().await, Vec::<String>::new());
}

#[tokio::test(start_paused = true)]
async fn log_lines_are_emitted_only_while_someone_watches() {
    let launcher = FakeLauncher::new().behave(
        "alice",
        Behaviour {
            lines: vec!["listening".into()],
            ..Behaviour::default()
        },
    );
    let (manager, recorder, _journal) = manager(&[agent("alice")], limit(2), launcher);
    drop(manager.acquire("alice").await.unwrap());
    assert!(log_events(&recorder).is_empty(), "nobody watches yet");
    assert_eq!(manager.logs("alice").unwrap(), ["listening"]);

    let watch = manager.watch_log("alice").unwrap();
    assert_eq!(watch.backlog(), ["listening"]);
    manager.log("alice", "sandbox: created").unwrap();
    drop(watch);
    manager.log("alice", "unseen").unwrap();

    assert_eq!(log_events(&recorder), ["alice sandbox: created"]);
    assert_eq!(
        manager.logs("alice").unwrap(),
        ["listening", "sandbox: created", "unseen"]
    );
}

#[tokio::test(start_paused = true)]
async fn an_unknown_agent_is_an_error_everywhere() {
    let (manager, _recorder, _journal) = manager(&[agent("alice")], limit(2), FakeLauncher::new());
    let unknown = ManagerError::UnknownAgent {
        agent: "zoe".into(),
    };
    assert_eq!(manager.acquire("zoe").await.err(), Some(unknown.clone()));
    assert_eq!(manager.stop("zoe").await, Err(unknown.clone()));
    assert_eq!(manager.logs("zoe"), Err(unknown.clone()));
    assert!(manager.watch_log("zoe").is_err());
    assert_eq!(manager.log("zoe", "x"), Err(unknown));
}

#[tokio::test(start_paused = true)]
async fn restart_stops_then_starts_again() {
    let (manager, recorder, journal) = manager(
        &[with_after_stop(agent("alice"))],
        limit(2),
        FakeLauncher::new(),
    );
    manager.start("alice").await.unwrap();
    manager.restart("alice").await.unwrap();
    settle().await;
    assert_eq!(statuses(&manager)[0].1, AgentStatus::Ready);
    assert_eq!(
        states(&recorder),
        [
            "alice Starting",
            "alice Ready",
            "alice Stopped",
            "alice Starting",
            "alice Ready"
        ]
    );
    let entries = entries(&journal);
    assert_eq!(entries.iter().filter(|e| *e == "alice launch").count(), 2);
    assert!(entries.contains(&"alice afterStop done".to_owned()));
}

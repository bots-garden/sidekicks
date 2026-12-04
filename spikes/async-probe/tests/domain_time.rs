//! The domain on tokio with a paused clock: idle stop and the order of a quit, with no real wait.
//! `#[tokio::test(start_paused = true)]` jumps the clock to the next timer, so ten idle minutes
//! cost microseconds, and the tests need no zgui at all.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_probe::domain::{IdleEnd, Log, Proc, idle_stop, shutdown};

#[tokio::test(start_paused = true)]
async fn idle_stop_fires_after_the_idle_time_and_activity_restarts_the_countdown() {
    let real = std::time::Instant::now();
    let start = tokio::time::Instant::now();
    let (tx, rx) = async_channel::unbounded();
    let idle = tokio::spawn(idle_stop(Duration::from_secs(600), rx));
    tokio::time::sleep(Duration::from_secs(540)).await;
    tx.send(()).await.unwrap(); // activity at 9 minutes
    assert!(!idle.is_finished());
    tokio::time::sleep(Duration::from_secs(540)).await; // 18 minutes: still within 10 of activity
    assert!(!idle.is_finished());
    assert_eq!(idle.await.unwrap(), IdleEnd::Idle);
    // 9 + 10 minutes: virtual time says so, the wall clock says almost nothing.
    assert_eq!(start.elapsed(), Duration::from_secs(540 + 600));
    assert!(
        real.elapsed() < Duration::from_secs(1),
        "{:?}",
        real.elapsed()
    );
}

struct Fake {
    name: &'static str,
    cancel_hangs: bool,
    /// `None` = never ends.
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
    async fn cancel_turn(&self) {
        if self.cancel_hangs {
            std::future::pending::<()>().await;
        }
    }
    async fn stop(&self) {
        wait(self.stop_after).await;
        self.note("process ended");
    }
    fn kill(&self) {
        self.note("kill signal");
    }
    async fn after_stop(&self) {
        self.note("afterStop starts");
        wait(self.after_stop_takes).await;
    }
}

#[tokio::test(start_paused = true)]
async fn a_quit_is_ordered_and_bounded_whatever_the_agents_do() {
    let real = std::time::Instant::now();
    let clock = tokio::time::Instant::now();
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    let mk = |name, stop_after, after_stop_takes| {
        Arc::new(Fake {
            name,
            cancel_hangs: false,
            stop_after,
            after_stop_takes,
            log: log.clone(),
            clock,
        })
    };
    // good: ends in 1 s, afterStop 2 s. hung: never ends. slow: ends, afterStop never ends.
    let agents = vec![
        mk(
            "good",
            Some(Duration::from_secs(1)),
            Some(Duration::from_secs(2)),
        ),
        mk("hung", None, Some(Duration::from_secs(1))),
        mk("slow", Some(Duration::from_secs(2)), None),
    ];
    shutdown(
        &agents,
        Duration::from_secs(5),
        Duration::from_secs(30),
        &log,
        clock,
    )
    .await;

    let events = log.lock().unwrap().clone();
    for (t, e) in &events {
        println!("{:>6.1}s  {e}", t.as_secs_f64());
    }
    let at = |what: &str| {
        events
            .iter()
            .find(|(_, e)| e == what)
            .unwrap_or_else(|| panic!("no {what}"))
            .0
    };
    // Each agent's afterStop starts only after its process ended (or was killed).
    assert!(at("good: process ended") <= at("good: afterStop starts"));
    assert!(at("hung: kill signal") <= at("hung: afterStop starts"));
    assert!(at("slow: process ended") <= at("slow: afterStop starts"));
    // A hung agent is killed once `grace` has passed, not before.
    assert_eq!(at("hung: kill signal"), Duration::from_secs(5));
    // A hung afterStop is cut at its own timeout (counted from its start).
    assert_eq!(at("slow: afterStop timed out"), Duration::from_secs(2 + 30));
    // The agents go through the steps concurrently: the quit lasts as long as the slowest one
    // (slow: 2 s to end, then its afterStop cut at 30 s).
    assert_eq!(clock.elapsed(), Duration::from_secs(32));
    assert!(real.elapsed() < Duration::from_secs(1));
}

#[tokio::test(start_paused = true)]
async fn the_worst_case_is_two_graces_plus_the_after_stop_timeout() {
    let clock = tokio::time::Instant::now();
    let log: Log = Arc::new(Mutex::new(Vec::new()));
    // Everything hangs: the turn cannot be cancelled, the process does not end, afterStop hangs.
    let agent = Arc::new(Fake {
        name: "stuck",
        cancel_hangs: true,
        stop_after: None,
        after_stop_takes: None,
        log: log.clone(),
        clock,
    });
    shutdown(
        &[agent],
        Duration::from_secs(5),
        Duration::from_secs(30),
        &log,
        clock,
    )
    .await;
    assert_eq!(clock.elapsed(), Duration::from_secs(5 + 5 + 30));
}

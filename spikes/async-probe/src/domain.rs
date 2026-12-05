//! The domain side. **Nothing here imports zgui** (rule of the project, ADR 0006).
//!
//! It only knows channels and futures, so the same code runs under any executor.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// One thing that happened (a chunk of an answer, a state change…), stamped when it was produced.
#[derive(Debug)]
pub struct Event {
    pub seq: u64,
    pub at: Instant,
    pub chunk: &'static str,
}

/// What the receiving side saw, filled by the bridge.
#[derive(Default)]
pub struct Stats {
    pub latencies: Vec<Duration>,
    pub out_of_order: u64,
    pub last_seq: Option<u64>,
    pub batches: Vec<usize>,
}

impl Stats {
    pub fn record(&mut self, ev: &Event, now: Instant) {
        self.latencies.push(now.duration_since(ev.at));
        if let Some(last) = self.last_seq
            && ev.seq != last + 1
        {
            self.out_of_order += 1;
        }
        self.last_seq = Some(ev.seq);
    }
}

pub type SharedStats = Arc<Mutex<Stats>>;

pub fn percentile(sorted: &[Duration], p: f64) -> Duration {
    if sorted.is_empty() {
        return Duration::ZERO;
    }
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

/// Emits `rate` events per second for `total` events, from a tokio task, into an unbounded channel.
///
/// Unbounded on purpose: the producer (an agent's stream) must never be slowed down by the
/// interface; what the interface cannot keep up with must show as a growing queue, which the
/// probe reports.
pub fn spawn_producer(
    handle: &tokio::runtime::Handle,
    tx: async_channel::Sender<Event>,
    rate: u32,
    total: u64,
) -> tokio::task::JoinHandle<()> {
    handle.spawn(async move {
        // One timer tick per millisecond, `rate / 1000` events per tick (at least one every
        // `1000 / rate` ms), so 500/s is one event every 2 ms and 5000/s five per millisecond.
        let per_tick = (rate as f64 / 1000.0).max(1.0 / 1000.0);
        let mut owed = 0.0;
        let mut seq = 0;
        let mut tick = tokio::time::interval(Duration::from_millis(1));
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Burst);
        while seq < total {
            tick.tick().await;
            owed += per_tick;
            while owed >= 1.0 && seq < total {
                owed -= 1.0;
                seq += 1;
                let ev = Event {
                    seq,
                    at: Instant::now(),
                    chunk: "chunk of an answer ",
                };
                if tx.send(ev).await.is_err() {
                    return;
                }
            }
        }
    })
}

/// Stops an agent after `idle` without activity (`stopIdleAgentsAfter`): every message on
/// `activity` restarts the countdown, and the function returns when the countdown ends or every
/// sender is gone.
pub async fn idle_stop(idle: Duration, activity: async_channel::Receiver<()>) -> IdleEnd {
    loop {
        tokio::select! {
            got = activity.recv() => if got.is_err() { return IdleEnd::Closed },
            () = tokio::time::sleep(idle) => return IdleEnd::Idle,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum IdleEnd {
    Idle,
    Closed,
}

/// What the shutdown needs from an agent process (the real one is `sidekicks-agents`).
pub trait Proc: Send + Sync + 'static {
    fn name(&self) -> &str;
    /// `session/cancel` for the turn in progress, if any.
    fn cancel_turn(&self) -> impl Future<Output = ()> + Send;
    /// Closes the agent's input and waits for the process to end.
    fn stop(&self) -> impl Future<Output = ()> + Send;
    /// Ends the process now.
    fn kill(&self);
    /// The `afterStop` command, in the agent's workspace.
    fn after_stop(&self) -> impl Future<Output = ()> + Send;
}

pub type Log = Arc<Mutex<Vec<(Duration, String)>>>;

/// The order of a quit, written once for all agents:
///
/// 1. the caller has already stopped accepting prompts (nothing new starts);
/// 2. every running turn is cancelled, concurrently, within `grace`;
/// 3. every agent is stopped concurrently; one that has not ended after `grace` is killed;
/// 4. **after its own process has ended** each agent's `afterStop` runs, bounded by
///    `after_stop_timeout` (30 s in the Go version), concurrently with the other agents.
///
/// So the quit takes at most `2 * grace + after_stop_timeout`, whatever the agents do.
pub async fn shutdown<P: Proc>(
    agents: &[Arc<P>],
    grace: Duration,
    after_stop_timeout: Duration,
    log: &Log,
    clock_start: tokio::time::Instant,
) {
    let note = |what: String| {
        log.lock().unwrap().push((clock_start.elapsed(), what));
    };
    futures::future::join_all(agents.iter().map(|a| async {
        let _ = tokio::time::timeout(grace, a.cancel_turn()).await;
        note(format!("{}: turn cancelled", a.name()));
    }))
    .await;
    futures::future::join_all(agents.iter().map(|a| async {
        if tokio::time::timeout(grace, a.stop()).await.is_err() {
            a.kill();
            note(format!("{}: killed", a.name()));
        } else {
            note(format!("{}: stopped", a.name()));
        }
        if tokio::time::timeout(after_stop_timeout, a.after_stop())
            .await
            .is_err()
        {
            note(format!("{}: afterStop timed out", a.name()));
        } else {
            note(format!("{}: afterStop done", a.name()));
        }
    }))
    .await;
}

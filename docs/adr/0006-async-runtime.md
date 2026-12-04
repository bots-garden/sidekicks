# ADR 0006 — Async runtime and the bridge between worker tasks and the UI thread

- **Status**: proposed (2026-12-04) — measured headless on Linux, then run in a real window on the owner's Mac (macOS 27.2): see "Verified on the Mac". Waiting for the owner's acceptance
- **Date**: 2026-12-04
- **Issue**: [#21 — Spike: async runtime and the bridge between worker tasks and the zgui UI thread](https://github.com/bots-garden/sidekicks/issues/21)
- **Builds on**: ADR 0002 (zgui), ADR 0003 (ACP client library)

## Context

ACP connections, agent processes, idle timers, file watchers and terminals are I/O bound and live in the domain crates, which **never import zgui** (project rule). zgui keeps nodes and reactive values on the UI thread; it offers `background` and `blocking` (work on a worker, result back on the UI thread), `spawn`/`spawn_local` (tasks polled **on** the UI thread), `spawn_stream` and `signal_from_stream`, and `ui().post`/`ui().run` (a `Send` handle that queues a closure for the next frame). Two questions: **which runtime do the domain crates run on**, and **how do their events reach the interface** (the Go frontend batches stream chunks per frame; at 500 events/s the interface must not redraw 500 times).

The spike (`spikes/async-probe`, own workspace, same zgui revision as the other probes) has a `domain` module that imports no zgui, a `bridge` module that is the only one that does, and five test files plus a window binary. zgui revision `b985e192`; tokio 1; tests run in release mode.

## Findings that shaped the decision

**1. zgui does not need tokio, and tokio's channels need no runtime.** The UI thread has its own single-threaded task pool; `tokio::sync` and `futures`/`async-channel` channels can be awaited there with nothing installed (zgui's own documentation says so, and the probe relies on it: its UI-side receivers are `async_channel`). What needs a runtime is `tokio::time`, `tokio::net`, `tokio::fs` and libraries built on them. zgui offers the `tokio` feature (`zgui::tokio`) for that: `install()` builds a runtime, `install_handle(handle)` adopts the application's own. Both route `background`/`blocking` to tokio **and poll the UI-thread pool inside the runtime context**, so a UI task may await a tokio timer directly (verified).

**2. The ACP client does not need tokio.** The same `Scenario::Smoke` (initialize, `session/new`, one prompt with streamed chunks, from spike #19, against its fake agent) passes on three executors: `futures::executor::block_on` with no runtime at all, a tokio multi-thread runtime, and zgui's default background pool (4 threads, no reactor). So the choice of runtime is not forced by the ACP crate (ADR 0003 already said it depends on `futures` and `async-io`).

**3. Domain code that sleeps does need a runtime context**: `tokio::time::sleep` under a bare `block_on` panics (`there is no reactor running`; a test records it). A domain crate that uses tokio timers is therefore not runnable on any executor.

**4. What tokio buys for the domain: tests with a paused clock.** `#[tokio::test(start_paused = true)]` jumps the clock to the next timer. The probe's idle stop (10 idle minutes, activity at minute 9 restarts the countdown) is checked in microseconds of wall time; so is a complete quit with a hung agent (32 virtual seconds). Idle stop, the limit/eviction logic, queues with timeouts and `afterStop` (issue #45) are exactly this kind of code; without tokio the domain would need its own clock abstraction.

**5. The bridge shape does not matter for speed; it matters for cancellation.** A tokio task emits events into an unbounded channel; the test thread is the UI thread and runs a frame every 16.7 ms. Three bridges, each writing a text signal and a counter shown by a reactive view (3 s per row, 0 lost and 0 out of order in all six rows):

| Bridge | Rate | View re-runs (180 frames) | Latency p50 / p99 / max | Frame (flush) p50 / p99 / max |
| --- | --- | --- | --- | --- |
| `ui().post` per event (forwarder task) | 500/s | 180 | 8.4 / 17.6 / 19.9 ms | 0.014 / 0.026 / 0.028 ms |
| `spawn_stream`, one write per event | 500/s | 180 | 8.2 / 17.9 / 19.9 ms | 0.017 / 0.051 / 0.061 ms |
| UI task draining per wake, one write per batch | 500/s | 181 | 8.2 / 18.2 / 20.3 ms | 0.020 / 0.036 / 0.047 ms |
| `ui().post` per event | 5 000/s | 180 | 8.4 / 18.0 / 19.7 ms | 0.055 / 0.115 / 0.140 ms |
| `spawn_stream`, one write per event | 5 000/s | 180 | 8.2 / 17.7 / 19.3 ms | 0.059 / 0.113 / 0.140 ms |
| UI task draining per wake, one write per batch | 5 000/s | 180 | 8.0 / 17.8 / 19.8 ms | 0.032 / 0.055 / 0.073 ms |

The reactive view runs **once per frame whatever the bridge and the rate** (180 runs for 180 frames, at 500 and at 5 000 events/s): zgui already coalesces signal writes within a flush, so "one frame batch, as in the Go frontend" is the default behaviour, not something to build. The latency is the frame period (a write waits for the next frame). Draining per wake is the cheapest at 5 000/s and lets one handler see the whole batch (useful when each event changes a list, not only a string).

**Cancellation is where they differ.** Tasks on the UI pool belong to the scope that started them. Unmounting the view cancels the task, which drops the receiver, so the producer's next `send` fails and it stops (verified for both UI-side bridges; no leak, no growing queue). The `ui().post` forwarder runs in `background`, which zgui documents as *discard the result, not stop the work*: it keeps running after the view is gone until the channel closes, posting closures to a UI that no longer listens.

**6. `install()` abandons work on exit.** Its guard drops the runtime with `shutdown_background`, so agents still being stopped would be abandoned. `install_handle` takes a runtime the application owns, and dropping its guard shuts nothing down (verified), so the application's own shutdown runs first.

## Decisions

### 1. One tokio multi-thread runtime, owned by the `sidekicks` binary

`main` builds the runtime, gives zgui a handle with `zgui::tokio::install_handle` (before the window opens: it must precede the first `background` call or it fails with `AlreadyRunning`), and shuts the runtime down itself after the graceful shutdown (decision 4). Domain crates may use `tokio::time`, `tokio::sync`, `select!`, `spawn`; their tests use `start_paused` for anything with time. The workspace enables tokio features explicitly (`rt-multi-thread`, `time`, `sync`, `macros`; `test-util` in dev) and **only the binary builds the runtime**. Crates that need no timer (the ACP client, parsers, the store) stay runtime-agnostic: they take and return futures and channels, so they can also be tested with `futures::executor::block_on`. `smol` was not tried: it would give up the paused clock and zgui's first-class integration for nothing the probe needed.

### 2. Events cross from the domain to the interface through a channel and a UI-side task

The domain never receives a UI handle and never imports zgui. It writes to an **unbounded channel** (`async-channel`, verified; `tokio::sync::mpsc` through `zgui::tokio::spawn_receiver` is documented by zgui and **not run** here) held by `sidekicks-events` (#25). In `sidekicks-ui`, **one helper** spawns a UI-thread task (`spawn_local`) that awaits the channel, drains what is queued (`try_recv`) and applies the batch to signals in one write. That is the only place that connects the two worlds; `ui().post` is kept for the rare case of a callback from a foreign thread (a C library, `notify`'s watcher thread) and is not the event path.

Unbounded because an agent's stream must never be slowed by the interface; a queue that grows is a symptom the probe reports (the backlog was 0 in every row) and the policy for a stalled UI (coalescing text chunks of one message) belongs in #25.

### 3. Rules

1. Domain crates import nothing from zgui; `sidekicks-ui` is the only crate that does (`sidekicks-app` does not either: it returns plain data and channels).
2. **No signal, node or component handle leaves the UI thread**; workers send plain `Send + 'static` data. A signal is `Send`, but zgui documents that reading it off the UI thread silently does not subscribe and that writing it there is "impossible to reason about".
3. Work that takes real time (parsing, hashing, a blocking driver) is `blocking`/`background`; **waiting is free on the UI thread, working is not**.
4. **Cancellation lives in the domain**: closing the channel or a cancellation signal stops the work. Dropping a UI-side `Background` only discards its result.
5. A subscription is a UI task owned by the scope of the view that shows it, never a `background` forwarder, so it disappears with the view.
6. Timers in the domain use tokio's; anything with a delay is tested with a paused clock.
7. One runtime, owned by `main`; nothing else builds one (tests may build their own).

### 4. Shutdown order

Closing the window is a request (`on_close_request`, `CloseResponse::Veto`; `Windows::quit` ends the application): the interface vetoes the first one, shows "stopping agents…", runs the shutdown on the runtime, then calls `quit`. The shutdown itself is domain code (`domain::shutdown` in the probe, a seed for #45):

1. new prompts are refused;
2. every turn in progress is cancelled (`session/cancel`), concurrently, within `grace`;
3. every agent is stopped concurrently (input closed, process awaited); one still alive after `grace` is killed;
4. **after its own process has ended**, each agent's `afterStop` runs in its workspace, bounded by 30 s (issue #45; the schema says it runs each time the process ends, including when Sidekicks quits), concurrently with the other agents;
5. the runtime is shut down; then the process exits.

Bound: `2 × grace + afterStop timeout` whatever the agents do. With a paused clock the probe checks, with a good agent, a hung one and one with a hanging `afterStop`: every agent's `afterStop` starts after its own process ended or was killed, a hung agent is killed exactly at `grace`, a hanging `afterStop` is cut at its timeout, the whole quit lasts as long as the slowest agent, and the worst case (nothing answers) lasts exactly `5 + 5 + 30` virtual seconds for `grace = 5 s`. A second close request during the shutdown stays vetoed; the interface offers no "force quit" in 1.0.0 (to revisit if the 30 s is felt).

## Verified on the Mac (owner, 2026-12-04, `cargo run --release --bin window`)

- **An idle window redraws by itself when events arrive**: without touching the window, the counter climbed and the text scrolled. The platform wake-up path (`Ui` queue ping) works on macOS.
- **The window was smooth.**
- **The close flow works**: the first close does not close the window, "stopping agents…" appears, then the log of the three fake agents, and the application quits by itself after about 6 s.
- **A first run showed only a black window**: the probe set no text colour or background, the same cause as in #18 (zgui draws black text unless the element sets a colour; the window is dark in dark mode). Fixed in the probe. For the application: every root element sets its colours from the theme tokens (ADR 0002, decision 7).

## Not verified

- **The size of the window's load.** The owner reported the window smooth; the p99 latency shown in the HUD was not reported, and whether `RATE=5000` was run was not stated.
- **macOS, Windows and Linux desktop.** Everything ran on Linux, headless.
- **Frames at the level measured**: the flush only (no style, layout or paint, no GPU). The numbers show the bridge is not the bottleneck; they say nothing about what a conversation of long messages costs to draw (the conversation view issues).
- **`tokio::process`** and **file watchers** (`notify`) were not tried: the ACP crate spawns its own process (ADR 0003) and zgui-terminal uses its own PTY threads. Both are expected to be thread-based and agnostic; to confirm in #45 and the configuration watcher.
- **`tokio::sync::mpsc` through `spawn_receiver`**: documented, not run.
- **A UI stalled for seconds** (a long modal operation) with a fast producer: the queue grows without bound; coalescing is #25's job and was not designed here.
- `smol` and `async-std` were not tried.

## Consequences

- The workspace depends on `tokio` (features above), `futures`, `async-channel`, and `zgui` with its `tokio` feature in `sidekicks-ui`/`sidekicks`; `Cargo.lock` is committed (bump of zgui/tokio is deliberate, as for the other pinned crates).
- #25 (events) is specified as unbounded channels with a coalescing policy and no UI handle in the domain; #45 gets the shutdown order, the idle-stop and the paused-clock test pattern; #23 (workspace) and #24 pick up rules 1 and 7; #28 (testkit) provides helpers for paused-clock tests; the `sidekicks-ui` bridge helper becomes its own small issue or part of the first conversation view.
- `spikes/async-probe` stays as the seed of #25 (bridge helper, `domain.rs` shutdown and idle stop) and of #45; it is deleted by the last of them. Its `window` binary stays until the Mac run has answered the open points above.

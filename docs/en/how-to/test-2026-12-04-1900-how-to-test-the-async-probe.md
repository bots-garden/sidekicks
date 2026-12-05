# How to test the async probe (issue #21)

> **Test guide — 2026-12-04 19:00 CET**, for the repository on branch `21-async-runtime-spike` (probe `spikes/async-probe`, ADR [0006](../../adr/0006-async-runtime.md)). When the probe changes, write a new `test-<date>-<time>-…` file.

The probe checks how work done off the UI thread (agents, timers) reaches the zgui interface. Everything that can run without a window was run in the development sandbox (Linux, headless) and is recorded in the ADR. **What only you can check is on a Mac, with a real window**: that is the second part.

## 1. The automated checks (any machine with the Rust toolchain)

```bash
cd spikes/acp-probe && cargo build --bin fake_agent   # the fake ACP agent the tests start
cd ../async-probe
cargo test --release -- --nocapture --test-threads=1
```

Expected: 5 test files pass (`acp_executors`, `cancel`, `domain_time`, `stream`, `tokio_install`). `stream` takes about 18 s and prints a table: for 500 and 5 000 events/s and three bridges, `delivered` equals the total, `out of order` is 0, `view runs` is about 180 (60 frames/s for 3 s: one redraw per frame whatever the rate). The first build downloads and compiles zgui (a few minutes).

Send me the table if its numbers differ a lot from the ADR's: the latencies on a Mac are what is interesting.

## 2. The window (macOS)

```bash
cd spikes/async-probe
cargo run --release --bin window            # 500 events per second
RATE=5000 cargo run --release --bin window  # ten times more
```

What you should see:

1. A window titled "Sidekicks — async probe" with a line of counters (**events received**, **view runs**, **latency p99 / max over the last second**) and a text that grows (it keeps its last 20 000 characters). **Without touching the window**, the counter must climb and the text must scroll: that is the point (an idle window redrawing by itself when events arrive). If it only moves when you move the mouse, say so: it is the wake-up path of the platform.
2. The window must stay responsive (resize, move) at `RATE=5000`.
3. **Close the window** (red button). It must **not** close at once: a "stopping agents…" line appears, then a log of three fake agents (`good`, `hung`, `slow-afterStop`) with times, ending with "all stopped, quitting", then the application quits by itself, after about 6 s (`hung` is killed at 3 s, the slow `afterStop` is cut at 6 s, 5 s after it started). Closing again during that time must do nothing.

Report in issue #21: what you saw for each of the three points, the p99 latency shown at 500 and at 5 000 events/s, and whether the window felt smooth.

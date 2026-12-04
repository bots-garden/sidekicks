# ADR 0005 — The history store: redb, behind a small trait

- **Status**: proposed (2026-12-04) — measured on Linux (arm64, a sandbox); not run on macOS yet (see "Not verified"). The migration question (decision 5) is the owner's.
- **Date**: 2026-12-04
- **Issue**: [#20 — Spike: embedded store for the history](https://github.com/bots-garden/sidekicks/issues/20)
- **Replaces**: the history store of the Go version

## Context

The history holds channels, their members and their messages. What the application asks of it (`sidekicks-store`, called by `sidekicks-channels`):

- **append one turn atomically**: the person's message and the agents' answers are written together or not at all;
- **last N messages of a channel** (opening a channel), **messages after a given id** (the "unseen context" an agent has not received yet), a **count**, and a **substring search** across channels;
- a few **small values** (schema version, settings of the store);
- survive the application being killed at any time, and **never lose a message that was acknowledged**;
- a **second instance of the application on the same folder must be detected**, not silently allowed to corrupt anything.

The volume is modest (a person typing and agents answering) but the history grows for years, so the spike measures 100 000 messages (77 MiB of text) as an upper bound.

The spike (`spikes/store-probe`, own workspace) implements one `Store` trait over three embedded engines and measures them with the same code: [redb](https://crates.io/crates/redb) 5.0.1, [fjall](https://crates.io/crates/fjall) 3.1.13 (an LSM tree) and [rusqlite](https://crates.io/crates/rusqlite) 0.43.0 with a bundled SQLite. Keys are `msg/<channel>/<ulid>` ([`ulid`](https://crates.io/crates/ulid) 1.2.1), so a channel's messages sort by time under one prefix. Each append is one durable transaction (fsync before returning). Messages are 5–250 words of generated text (deterministic generator), written in batches of 100 spread over 10 channels.

## Measurements

All numbers: release build, one run, a Linux sandbox (arm64). Reproduce with `store-probe <bench|latency|crash|lock> <redb|fjall|sqlite> <dir>` (`cargo build --release --features redb,fjall,sqlite`).

**One turn (two messages, durable commit), 2 000 turns:**

| Engine | p50 | p95 | p99 | worst |
| --- | --- | --- | --- | --- |
| redb | 0.14 ms | 0.22 ms | 0.29 ms | 2.06 ms |
| fjall | 0.10 ms | 0.15 ms | 0.23 ms | 7.14 ms |
| SQLite (WAL, `synchronous=FULL`) | 0.05 ms | 0.15 ms | 0.17 ms | 0.66 ms |

**100 000 messages, in batches of 100:**

| Engine | Write | Disk size (text 77.3 MiB) | Last 50 | After id (100) | Count of a 10 000-message channel | Search, no hit (100 000 scanned) | Search, 100 hits | Reopen |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| redb | 0.45 s (223 k msg/s) | 136.0 MiB | 13 µs | 26 µs | 1.1 ms | 38 ms | 1 ms | < 1 ms |
| fjall | 0.36 s (277 k msg/s) | 124.4 MiB | 29 µs | 41 µs | 2.7 ms | 67 ms | 1 ms | 32 ms |
| SQLite | 0.36 s (280 k msg/s) | 101.8 MiB | 21 µs | 39 µs | 1.1 ms | 56 ms | 2 ms | < 1 ms |

**Peak resident memory during the 100 000-message run:** redb 138 MiB, fjall 145 MiB, SQLite 14 MiB. (redb's default page cache is 1 GiB, `Builder::set_cache_size`; it only fills as data is read and written. Cap it explicitly — see consequences.)

**Crash safety.** A child process commits one turn at a time and acknowledges each id on a file; the parent `SIGKILL`s it at a random moment, reopens the store and checks that every acknowledged message is there. 20 rounds each:

| Engine | Rounds | Messages acknowledged | Missing after reopen | Worst reopen | Failures |
| --- | --- | --- | --- | --- | --- |
| redb | 20 | 98 638 | 0 | 28 ms | none |
| fjall | 20 | 95 614 | 0 | 65 ms | none |
| SQLite | 20 | 232 824 | 0 | 1 ms | none |

**Second instance on the same folder** (one process holds the store, a second opens it):

| Engine | Second open | After the holder is killed |
| --- | --- | --- |
| redb | refused: `DatabaseAlreadyOpen` (recognised as "locked") | reopens, data kept |
| fjall | refused: `Locked` (after 210 ms) | reopens, data kept |
| SQLite | **opens** (shared access: two instances would both write) | reopens, data kept |

**Dependencies added** (crates beyond the probe's common 21 — `ulid`, `serde`, `serde_json`… — counted from `cargo tree`): redb **+1** (pure Rust), SQLite **+9** (including `libsqlite3-sys`, a C build of SQLite), fjall **+37** (including `lsm-tree`). **Clean release build of the probe** (18 cores, registry already downloaded, one run): no engine 1.5 s, redb 3.0 s, fjall 3.2 s, SQLite **21.3 s** (compiling the C amalgamation); binary size 0.47 MiB without an engine, +1.5 MiB redb, +2.0 MiB fjall, +2.4 MiB SQLite. All licences are permissive; `self_cell` (fjall) is `Apache-2.0 OR GPL-2.0-only`, which `deny.toml` would have to accept as the Apache-2.0 alternative. redb and SQLite need nothing special.

**What the numbers say.** Nothing separates the three on speed: a turn commits in well under a millisecond, opening a channel takes tens of microseconds, and a full scan of 100 000 messages for a search takes 40–70 ms. None lost a message in 20 `SIGKILL` rounds. The decision therefore rests on the other columns: dependencies and build, behaviour with a second instance, and fit with the access pattern.

## Decisions

### 1. Use redb

- **Pure Rust, one dependency**: no C build, no extra system library, the smallest addition to the dependency graph and to `cargo deny`. SQLite is C (it builds with the C toolchain the zgui libraries already require, so this is not decisive; it adds about 18 s to a clean build on 18 cores, more on a laptop or in CI. fjall's +37 crates are not worth it for this volume).
- **It refuses a second instance** with a clear error (`DatabaseAlreadyOpen`). SQLite would let two instances write the same file; for an application that keeps unseen-context state in memory, that must be an error the person can read, not a silent shared database.
- **The access pattern is key ranges** (`msg/<channel>/…`): last N is a reverse range, "after id" is a forward range from the id, count is a range length. This is a key-value shape; nothing in the application needs joins or ad-hoc queries.
- It is copy-on-write and ACID: it passed the kill test with no repair step.

**Runner-up: SQLite.** It was the fastest per turn, the smallest on disk and in memory, and the file can be opened with the `sqlite3` tool to inspect a history, which is a real advantage when helping a person. If the owner values inspectability over the second-instance behaviour, it is a reasonable choice, and the second-instance check would be an application-level lock file. The trait of decision 3 makes the switch a change inside one crate. fjall is not recommended: more crates, a 32–65 ms reopen, and the larger worst-case commit (7 ms), for no gain at this volume.

### 2. Key layout

One ordered key space in a single table, keys are UTF-8 strings, values are JSON (serde): readable in a debugger, tolerant of added fields.

| Key | Value |
| --- | --- |
| `channel/<id>` | channel record (name, description, created) |
| `channel-name/<name>` | `<id>` (unique names, rename-safe lookups) |
| `member/<channel>/<agent>` | membership record |
| `msg/<channel>/<ulid>` | message (author, text, timestamp, …) |
| `direct/<agent>` | direct-conversation channel id of an agent |
| `value/<key>` | small string values; `value/schema` holds the **schema version** |

- Message ids are **ULIDs**: unique, time-ordered, sortable as text. They are generated by `sidekicks-store` at append time. The probe draws random bits for each id, so two messages of the same millisecond are not guaranteed to sort in write order: #65 must use a monotonic generator (or a counter) for the messages of one turn. Not tried in the spike.
- A turn is one write transaction: all its `msg/…` keys, plus any `channel/…` change, commit together.
- `prefix_end` (the exclusive upper bound of a prefix) bounds a channel's range. Prefixes end with `/`, so a channel whose id starts with another's (`a` and `ab`) cannot leak into its range; the probe's ids are fixed-length ULIDs, so this is by construction rather than tested.
- **Schema version policy**: `value/schema` is read at open. A store with a newer version than the application knows is refused with a message ("this history was written by a newer Sidekicks"); an older one is migrated in one transaction before anything else runs. The first version is `1`.

### 3. Hide the engine behind a trait in `sidekicks-store`

`sidekicks-store` exposes a trait with the operations of the Context (append a turn, last N, after id, count, search, values) and an engine behind it. The probe's `Store` trait is the seed. This keeps the domain testable with an in-memory implementation (which `sidekicks-testkit`, #28, provides) and makes the engine replaceable if redb ever disappoints. Library types (`redb::Error`, …) never leave the crate.

### 4. A locked history is reported, and the application can fall back to memory

On `OpenError::Locked` the application shows a message that says another instance is using the history, and offers to **continue with a history held in memory only** (it is lost on exit, and the window says so) instead of refusing to start or, worse, opening the file anyway. The exact screens belong to #65 and the interface issues that follow. Any other open error is shown as is, with the path of the store.

### 5. Migrating a Go-era history: recommend a clean start (owner to decide)

The Go store is not readable by the Rust one; moving existing conversations means an export tool on the Go side and an importer here. **Recommendation: no migration for 1.0.0.** The configuration, which people spend time on, loads unchanged (rule 5 of the project); the history of conversations is rebuilt by the agents' own sessions and is not the part of the data people maintain. If the owner wants the history kept, it is a separate ticket (an exporter in the Go version writing JSON lines, an importer in `sidekicks-store` using the same key layout) and that ticket already exists: **#67 — Import of histories written by the Go application (if decided)**. **This is the owner's decision and is open**; the layout above must be fixed before #67 can be written either way.

## Not verified

- **macOS and Windows.** Everything ran on Linux in a sandbox, where `fsync` is cheap. On a Mac, a plain `fsync` does not necessarily flush the drive cache, and a full flush is costlier; how each engine handles it was not checked. The commands above reproduce all four measurements; the latency table in particular should be re-read on a Mac.
- **`SIGKILL` is not a power cut.** The kill test proves that a process death loses nothing acknowledged. It does not prove behaviour when the machine loses power mid-write; that rests on each engine's own claims.
- **Synthetic text.** Messages are generated words; real conversations (code blocks, long answers) change sizes, not shapes.
- **Search is a full scan** in all three engines (the probe does no indexing): 40–70 ms for 100 000 messages. If the history grows well beyond that, an index (SQLite FTS, or a separate structure) is a later change behind the trait.
- **redb default cache** is 1 GiB: set `set_cache_size` (the spike did not tune it), and know that redb does not shrink its file by itself: `Database::compact()` exists and should be called at a quiet moment if the history file ever needs to shrink after deletions.
- Several threads writing at once: the probe uses one writer, which is also how the application writes (one turn at a time per channel through the queue).

## Consequences

- `sidekicks-store` depends on `redb = "5"`, `ulid = "1"`, `serde`, `serde_json`; `Cargo.lock` is committed and a bump of redb is a deliberate change (as for zgui, the ACP crate and `yaml-edit`).
- `deny.toml` needs nothing beyond the permissive licences already accepted.
- The `Store` trait, the key helpers and the data generator of `spikes/store-probe` are the seed of #65 (store), #66 (search) and `sidekicks-testkit`'s in-memory store (#28); the crash, lock and latency commands remain a useful regression harness while #65 is built. `spikes/store-probe` is deleted by #65 once they are ported.
- The application sets an explicit redb cache size and handles `OpenError::Locked` (decision 4).
- #65, #66 (search) and #68 (unseen context) are adjusted to the key layout above. The migration question (decision 5) gates #67 only; it does not block #65.

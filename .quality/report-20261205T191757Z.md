# Quality report — 2026-12-05T19:17:57Z

- **Gate**: ✅ **PASS**
- **Commit**: `175c55b` on `25-event-bus`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #7 (previous: 2026-12-05T19:17:30Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 2 | ±0 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 2 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-events/src/bus.rs | 1 |
| crates/sidekicks-events/src/lib.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: -2)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 87 | -1 |
| classes | 19 | ±0 |
| fields | 20 | ±0 |
| cyclo | 93 | ±0 |
| complex | 55 | ±0 |
| lcom | 6 | ±0 |
| lines | 1593 | -10 |
| loc | 1419 | -9 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 36 | 26 | 297 |
| crates/sidekicks-events/src/bus.rs | 5 | 7 | 183 |
| crates/sidekicks-events/src/coalesce.rs | 5 | 5 | 88 |
| crates/sidekicks-events/src/recorder.rs | 4 | 5 | 134 |
| crates/sidekicks-events/src/core.rs | 3 | 15 | 347 |
| crates/sidekicks-events/src/catalogue.rs | 2 | 20 | 142 |
| crates/sidekicks-acp/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-agents/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-app/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-channels/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-config/src/lib.rs | 0 | 1 | 7 |
| crates/sidekicks-creator/src/lib.rs | 0 | 1 | 3 |
| crates/sidekicks-events/src/emitter.rs | 0 | 1 | 121 |
| crates/sidekicks-events/src/lib.rs | 0 | 1 | 43 |
| crates/sidekicks-lifecycle/src/lib.rs | 0 | 1 | 3 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 1 | 2026-12-05T18:44:51Z | 0 | 0 | 0 | 36 | PASS |
| 2 | 2026-12-05T18:45:01Z | 0 | 0 | 0 | 36 | PASS |
| 3 | 2026-12-05T18:47:02Z | 0 | 0 | 0 | 36 | PASS |
| 4 | 2026-12-05T19:04:45Z | 0 | 1 | 0 | 36 | FAIL |
| 5 | 2026-12-05T19:05:06Z | 0 | 0 | 0 | 36 | PASS |
| 6 | 2026-12-05T19:17:30Z | 0 | 0 | 2 | 55 | FAIL |
| 7 | 2026-12-05T19:17:57Z | 0 | 0 | 0 | 55 | PASS |

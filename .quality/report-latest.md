# Quality report — 2026-12-05T19:05:06Z

- **Gate**: ✅ **PASS**
- **Commit**: `2684422` on `120-setup-script-tests`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #5 (previous: 2026-12-05T19:04:45Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| warning | 0 | -1 |
| note | 0 | -8 |

### Top rules

_none_

### Most affected files

_none_

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 21 | ±0 |
| classes | 2 | ±0 |
| fields | 2 | ±0 |
| cyclo | 40 | ±0 |
| complex | 36 | ±0 |
| lcom | 1 | ±0 |
| lines | 431 | ±0 |
| loc | 368 | ±0 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 36 | 26 | 297 |
| crates/sidekicks-acp/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-agents/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-app/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-channels/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-config/src/lib.rs | 0 | 1 | 7 |
| crates/sidekicks-creator/src/lib.rs | 0 | 1 | 3 |
| crates/sidekicks-events/src/lib.rs | 0 | 1 | 7 |
| crates/sidekicks-lifecycle/src/lib.rs | 0 | 1 | 3 |
| crates/sidekicks-sbxcreate/src/lib.rs | 0 | 1 | 3 |
| crates/sidekicks-store/src/lib.rs | 0 | 1 | 5 |
| crates/sidekicks-testkit/src/lib.rs | 0 | 1 | 3 |
| crates/sidekicks-ui/src/lib.rs | 0 | 1 | 3 |
| crates/sidekicks-workspace/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks/src/main.rs | 0 | 1 | 7 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 1 | 2026-12-05T18:44:51Z | 0 | 0 | 0 | 36 | PASS |
| 2 | 2026-12-05T18:45:01Z | 0 | 0 | 0 | 36 | PASS |
| 3 | 2026-12-05T18:47:02Z | 0 | 0 | 0 | 36 | PASS |
| 4 | 2026-12-05T19:04:45Z | 0 | 1 | 0 | 36 | FAIL |
| 5 | 2026-12-05T19:05:06Z | 0 | 0 | 0 | 36 | PASS |

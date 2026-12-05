# Quality report — 2026-12-05T20:13:47Z

- **Gate**: ✅ **PASS**
- **Commit**: `2393d08` on `48-theme`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #14 (previous: 2026-12-05T20:11:49Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 9 | ±0 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 5 |
| editorconfig-checker:indent_size | 3 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-acp/src/connection.rs | 1 |
| crates/sidekicks-events/src/bus.rs | 1 |
| crates/sidekicks-events/src/lib.rs | 1 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 1 |
| crates/sidekicks-ui/src/theme/mod.rs | 1 |
| scripts/check-docs.sh | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: -2)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 213 | +2 |
| classes | 41 | +2 |
| fields | 72 | +2 |
| cyclo | 280 | +3 |
| complex | 156 | +1 |
| lcom | 18 | +1 |
| lines | 4234 | +26 |
| loc | 3812 | +24 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 36 | 26 | 309 |
| crates/sidekicks-ui/src/theme/tests.rs | 20 | 12 | 104 |
| crates/sidekicks-acp/src/connection.rs | 18 | 23 | 276 |
| crates/sidekicks-testkit/tests/fake_agent.rs | 13 | 18 | 170 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 11 | 29 | 209 |
| crates/sidekicks-acp/examples/acp_check.rs | 9 | 16 | 118 |
| crates/sidekicks-ui/src/theme/contrast.rs | 6 | 13 | 72 |
| crates/sidekicks-acp/src/convert.rs | 5 | 24 | 101 |
| crates/sidekicks-acp/tests/connection.rs | 5 | 10 | 280 |
| crates/sidekicks-events/src/bus.rs | 5 | 7 | 183 |
| crates/sidekicks-events/src/coalesce.rs | 5 | 5 | 88 |
| crates/sidekicks-testkit/fixtures/odd_agent.py | 5 | 5 | 24 |
| crates/sidekicks-events/src/recorder.rs | 4 | 5 | 134 |
| crates/sidekicks-acp/src/error.rs | 3 | 9 | 104 |
| crates/sidekicks-events/src/core.rs | 3 | 15 | 347 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 5 | 2026-12-05T19:05:06Z | 0 | 0 | 0 | 36 | PASS |
| 6 | 2026-12-05T19:17:30Z | 0 | 0 | 2 | 55 | FAIL |
| 7 | 2026-12-05T19:17:57Z | 0 | 0 | 0 | 55 | PASS |
| 8 | 2026-12-05T19:30:30Z | 0 | 1 | 0 | 84 | FAIL |
| 9 | 2026-12-05T19:31:01Z | 0 | 0 | 0 | 84 | PASS |
| 10 | 2026-12-05T19:36:00Z | 0 | 0 | 1 | 125 | FAIL |
| 11 | 2026-12-05T19:36:18Z | 0 | 0 | 0 | 125 | PASS |
| 12 | 2026-12-05T19:41:06Z | 0 | 0 | 0 | 125 | PASS |
| 13 | 2026-12-05T20:11:49Z | 0 | 0 | 2 | 155 | FAIL |
| 14 | 2026-12-05T20:13:47Z | 0 | 0 | 0 | 156 | PASS |

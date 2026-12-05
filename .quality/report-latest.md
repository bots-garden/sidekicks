# Quality report — 2026-12-05T19:31:01Z

- **Gate**: ✅ **PASS**
- **Commit**: `2d21b6e` on `28-testkit`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #9 (previous: 2026-12-05T19:30:30Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| warning | 0 | -1 |
| note | 3 | ±0 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 3 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-events/src/bus.rs | 1 |
| crates/sidekicks-events/src/lib.rs | 1 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 122 | ±0 |
| classes | 21 | ±0 |
| fields | 25 | ±0 |
| cyclo | 149 | ±0 |
| complex | 84 | ±0 |
| lcom | 7 | ±0 |
| lines | 2324 | ±0 |
| loc | 2081 | ±0 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 36 | 26 | 309 |
| crates/sidekicks-testkit/tests/fake_agent.rs | 13 | 18 | 170 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 11 | 29 | 209 |
| crates/sidekicks-events/src/bus.rs | 5 | 7 | 183 |
| crates/sidekicks-events/src/coalesce.rs | 5 | 5 | 88 |
| crates/sidekicks-testkit/fixtures/odd_agent.py | 5 | 5 | 24 |
| crates/sidekicks-events/src/recorder.rs | 4 | 5 | 134 |
| crates/sidekicks-events/src/core.rs | 3 | 15 | 347 |
| crates/sidekicks-events/src/catalogue.rs | 2 | 20 | 142 |
| crates/sidekicks-acp/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-agents/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-app/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-channels/src/lib.rs | 0 | 1 | 6 |
| crates/sidekicks-config/src/lib.rs | 0 | 1 | 7 |
| crates/sidekicks-creator/src/lib.rs | 0 | 1 | 3 |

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
| 8 | 2026-12-05T19:30:30Z | 0 | 1 | 0 | 84 | FAIL |
| 9 | 2026-12-05T19:31:01Z | 0 | 0 | 0 | 84 | PASS |

# Quality report — 2026-12-05T20:17:08Z

- **Gate**: ✅ **PASS**
- **Commit**: `8da24c1` on `32-config-model`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #15 (previous: 2026-12-05T20:13:47Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 20 | +11 |

### Top rules

| rule | count |
|---|---|
| editorconfig-checker:indent_size | 11 |
| rustfmt:fmt | 8 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-config/tests/model.rs | 9 |
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-acp/src/connection.rs | 1 |
| crates/sidekicks-config/src/lib.rs | 1 |
| crates/sidekicks-config/src/raw.rs | 1 |
| crates/sidekicks-events/src/bus.rs | 1 |
| crates/sidekicks-events/src/lib.rs | 1 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 1 |
| crates/sidekicks-ui/src/theme/mod.rs | 1 |
| scripts/check-docs.sh | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 302 | +89 |
| classes | 66 | +25 |
| fields | 149 | +77 |
| cyclo | 400 | +120 |
| complex | 210 | +54 |
| lcom | 27 | +9 |
| lines | 6213 | +1979 |
| loc | 5615 | +1803 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 36 | 26 | 309 |
| crates/sidekicks-ui/src/theme/tests.rs | 20 | 12 | 104 |
| crates/sidekicks-acp/src/connection.rs | 18 | 23 | 276 |
| crates/sidekicks-config/src/paths.rs | 13 | 15 | 121 |
| crates/sidekicks-testkit/tests/fake_agent.rs | 13 | 18 | 170 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 11 | 29 | 209 |
| crates/sidekicks-config/src/raw/parity.rs | 10 | 18 | 117 |
| crates/sidekicks-acp/examples/acp_check.rs | 9 | 16 | 118 |
| crates/sidekicks-config/src/problem.rs | 8 | 15 | 182 |
| crates/sidekicks-config/src/duration.rs | 7 | 21 | 166 |
| crates/sidekicks-ui/src/theme/contrast.rs | 6 | 13 | 72 |
| crates/sidekicks-acp/src/convert.rs | 5 | 24 | 101 |
| crates/sidekicks-acp/tests/connection.rs | 5 | 10 | 280 |
| crates/sidekicks-config/tests/model.rs | 5 | 10 | 329 |
| crates/sidekicks-events/src/bus.rs | 5 | 7 | 183 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 6 | 2026-12-05T19:17:30Z | 0 | 0 | 2 | 55 | FAIL |
| 7 | 2026-12-05T19:17:57Z | 0 | 0 | 0 | 55 | PASS |
| 8 | 2026-12-05T19:30:30Z | 0 | 1 | 0 | 84 | FAIL |
| 9 | 2026-12-05T19:31:01Z | 0 | 0 | 0 | 84 | PASS |
| 10 | 2026-12-05T19:36:00Z | 0 | 0 | 1 | 125 | FAIL |
| 11 | 2026-12-05T19:36:18Z | 0 | 0 | 0 | 125 | PASS |
| 12 | 2026-12-05T19:41:06Z | 0 | 0 | 0 | 125 | PASS |
| 13 | 2026-12-05T20:11:49Z | 0 | 0 | 2 | 155 | FAIL |
| 14 | 2026-12-05T20:13:47Z | 0 | 0 | 0 | 156 | PASS |
| 15 | 2026-12-05T20:17:08Z | 0 | 0 | 0 | 210 | PASS |

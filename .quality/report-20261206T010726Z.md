# Quality report — 2026-12-06T01:07:26Z

- **Gate**: ✅ **PASS**
- **Commit**: `5fbb648` on `40-sessions-turns`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #27 (previous: 2026-12-06T01:03:27Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 34 | ±0 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 18 |
| editorconfig-checker:indent_size | 15 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-config/tests/model.rs | 9 |
| crates/sidekicks-config/src/location.rs | 4 |
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-acp/src/connection.rs | 1 |
| crates/sidekicks-config/src/lib.rs | 1 |
| crates/sidekicks-config/src/raw.rs | 1 |
| crates/sidekicks-config/src/rules.rs | 1 |
| crates/sidekicks-config/src/schema.rs | 1 |
| crates/sidekicks-config/tests/location.rs | 1 |
| crates/sidekicks-config/tests/validation.rs | 1 |
| crates/sidekicks-events/src/bus.rs | 1 |
| crates/sidekicks-events/src/lib.rs | 1 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 1 |
| crates/sidekicks-ui/src/shell/mod.rs | 1 |
| crates/sidekicks-ui/src/shell/split.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 537 | +54 |
| classes | 99 | +17 |
| fields | 218 | +26 |
| cyclo | 813 | +102 |
| complex | 391 | +41 |
| lcom | 41 | +4 |
| lines | 11436 | +1339 |
| loc | 10432 | +1253 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 36 | 26 | 309 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-acp/examples/acp_check.rs | 20 | 28 | 202 |
| crates/sidekicks-ui/src/theme/tests.rs | 20 | 12 | 104 |
| crates/sidekicks-channels/src/message.rs | 19 | 36 | 418 |
| crates/sidekicks-config/src/catalogue.rs | 19 | 97 | 349 |
| crates/sidekicks-acp/src/connection.rs | 18 | 23 | 280 |
| crates/sidekicks-config/src/rules.rs | 16 | 23 | 172 |
| crates/sidekicks-config/src/locate.rs | 15 | 19 | 157 |
| crates/sidekicks-channels/src/event.rs | 13 | 22 | 313 |
| crates/sidekicks-config/src/paths.rs | 13 | 15 | 121 |
| crates/sidekicks-testkit/tests/fake_agent.rs | 13 | 18 | 170 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 11 | 33 | 258 |
| crates/sidekicks-config/src/raw/parity.rs | 10 | 18 | 119 |
| crates/sidekicks-config/tests/validation.rs | 10 | 15 | 425 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 18 | 2026-12-05T20:30:25Z | 0 | 0 | 2 | 334 | FAIL |
| 19 | 2026-12-05T20:30:50Z | 0 | 0 | 1 | 334 | FAIL |
| 20 | 2026-12-05T20:31:04Z | 0 | 0 | 0 | 334 | PASS |
| 21 | 2026-12-05T22:27:23Z | 0 | 0 | 0 | 334 | PASS |
| 22 | 2026-12-05T23:49:33Z | 0 | 0 | 0 | 346 | PASS |
| 23 | 2026-12-06T00:42:12Z | 0 | 0 | 0 | 346 | PASS |
| 24 | 2026-12-06T00:49:29Z | 0 | 0 | 0 | 348 | PASS |
| 25 | 2026-12-06T00:53:27Z | 0 | 0 | 0 | 350 | PASS |
| 26 | 2026-12-06T01:03:27Z | 0 | 0 | 0 | 350 | PASS |
| 27 | 2026-12-06T01:07:26Z | 0 | 0 | 0 | 391 | PASS |

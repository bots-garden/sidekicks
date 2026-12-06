# Quality report — 2026-12-06T01:03:27Z

- **Gate**: ✅ **PASS**
- **Commit**: `1979339` on `29-headless-ui-tests`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #26 (previous: 2026-12-06T00:53:27Z)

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
| funcs | 483 | ±0 |
| classes | 82 | ±0 |
| fields | 192 | ±0 |
| cyclo | 711 | ±0 |
| complex | 350 | ±0 |
| lcom | 37 | ±0 |
| lines | 10097 | ±0 |
| loc | 9179 | ±0 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 36 | 26 | 309 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-acp/examples/acp_check.rs | 20 | 26 | 200 |
| crates/sidekicks-ui/src/theme/tests.rs | 20 | 12 | 104 |
| crates/sidekicks-config/src/catalogue.rs | 19 | 97 | 349 |
| crates/sidekicks-acp/src/connection.rs | 18 | 23 | 276 |
| crates/sidekicks-config/src/rules.rs | 16 | 23 | 172 |
| crates/sidekicks-config/src/locate.rs | 15 | 19 | 157 |
| crates/sidekicks-config/src/paths.rs | 13 | 15 | 121 |
| crates/sidekicks-testkit/tests/fake_agent.rs | 13 | 18 | 170 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 11 | 29 | 209 |
| crates/sidekicks-config/src/raw/parity.rs | 10 | 18 | 119 |
| crates/sidekicks-config/tests/validation.rs | 10 | 15 | 425 |
| crates/sidekicks-config/tests/location.rs | 9 | 10 | 216 |
| crates/sidekicks-config/src/environment.rs | 8 | 21 | 213 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 17 | 2026-12-05T20:21:05Z | 0 | 0 | 0 | 319 | PASS |
| 18 | 2026-12-05T20:30:25Z | 0 | 0 | 2 | 334 | FAIL |
| 19 | 2026-12-05T20:30:50Z | 0 | 0 | 1 | 334 | FAIL |
| 20 | 2026-12-05T20:31:04Z | 0 | 0 | 0 | 334 | PASS |
| 21 | 2026-12-05T22:27:23Z | 0 | 0 | 0 | 334 | PASS |
| 22 | 2026-12-05T23:49:33Z | 0 | 0 | 0 | 346 | PASS |
| 23 | 2026-12-06T00:42:12Z | 0 | 0 | 0 | 346 | PASS |
| 24 | 2026-12-06T00:49:29Z | 0 | 0 | 0 | 348 | PASS |
| 25 | 2026-12-06T00:53:27Z | 0 | 0 | 0 | 350 | PASS |
| 26 | 2026-12-06T01:03:27Z | 0 | 0 | 0 | 350 | PASS |

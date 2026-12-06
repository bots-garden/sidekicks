# Quality report — 2026-12-06T01:22:15Z

- **Gate**: ✅ **PASS**
- **Commit**: `5902e6b` on `45-agent-manager`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #30 (previous: 2026-12-06T01:18:57Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 46 | +10 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 27 |
| editorconfig-checker:indent_size | 18 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-config/tests/model.rs | 9 |
| crates/sidekicks-config/src/location.rs | 4 |
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-agents/src/error.rs | 3 |
| crates/sidekicks-acp/src/connection.rs | 1 |
| crates/sidekicks-agents/src/lib.rs | 1 |
| crates/sidekicks-agents/src/manager.rs | 1 |
| crates/sidekicks-agents/src/registry.rs | 1 |
| crates/sidekicks-agents/tests/common/mod.rs | 1 |
| crates/sidekicks-agents/tests/manager.rs | 1 |
| crates/sidekicks-agents/tests/real_processes.rs | 1 |
| crates/sidekicks-agents/tests/shutdown.rs | 1 |
| crates/sidekicks-config/src/lib.rs | 1 |
| crates/sidekicks-config/src/raw.rs | 1 |
| crates/sidekicks-config/src/rules.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 703 | +154 |
| classes | 126 | +25 |
| fields | 288 | +70 |
| cyclo | 985 | +162 |
| complex | 480 | +82 |
| lcom | 52 | +10 |
| lines | 14652 | +2926 |
| loc | 13338 | +2644 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 43 | 38 | 442 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-acp/examples/acp_check.rs | 20 | 28 | 202 |
| crates/sidekicks-agents/src/manager.rs | 20 | 33 | 390 |
| crates/sidekicks-ui/src/theme/tests.rs | 20 | 12 | 104 |
| crates/sidekicks-channels/src/message.rs | 19 | 36 | 418 |
| crates/sidekicks-config/src/catalogue.rs | 19 | 97 | 349 |
| crates/sidekicks-acp/src/connection.rs | 18 | 23 | 280 |
| crates/sidekicks-agents/src/registry.rs | 17 | 47 | 306 |
| crates/sidekicks-config/src/rules.rs | 16 | 23 | 172 |
| crates/sidekicks-config/src/locate.rs | 15 | 19 | 157 |
| crates/sidekicks-channels/src/event.rs | 13 | 22 | 313 |
| crates/sidekicks-config/src/paths.rs | 13 | 15 | 121 |
| crates/sidekicks-testkit/tests/fake_agent.rs | 13 | 18 | 170 |
| crates/sidekicks-testkit/src/bin/fake_acp_agent.rs | 11 | 33 | 258 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 21 | 2026-12-05T22:27:23Z | 0 | 0 | 0 | 334 | PASS |
| 22 | 2026-12-05T23:49:33Z | 0 | 0 | 0 | 346 | PASS |
| 23 | 2026-12-06T00:42:12Z | 0 | 0 | 0 | 346 | PASS |
| 24 | 2026-12-06T00:49:29Z | 0 | 0 | 0 | 348 | PASS |
| 25 | 2026-12-06T00:53:27Z | 0 | 0 | 0 | 350 | PASS |
| 26 | 2026-12-06T01:03:27Z | 0 | 0 | 0 | 350 | PASS |
| 27 | 2026-12-06T01:07:26Z | 0 | 0 | 0 | 391 | PASS |
| 28 | 2026-12-06T01:13:38Z | 0 | 0 | 0 | 398 | PASS |
| 29 | 2026-12-06T01:18:57Z | 0 | 0 | 0 | 398 | PASS |
| 30 | 2026-12-06T01:22:15Z | 0 | 0 | 0 | 480 | PASS |

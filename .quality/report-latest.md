# Quality report — 2026-12-06T10:07:01Z

- **Gate**: ✅ **PASS**
- **Commit**: `14bccf2` on `36-settings-panel`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #36 (previous: 2026-12-06T04:29:00Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 69 | +14 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 47 |
| editorconfig-checker:indent_size | 21 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-config/tests/model.rs | 9 |
| crates/sidekicks-config/src/location.rs | 4 |
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-agents/src/error.rs | 3 |
| crates/sidekicks-app/tests/config.rs | 3 |
| crates/sidekicks-acp/src/connection.rs | 1 |
| crates/sidekicks-acp/src/waits.rs | 1 |
| crates/sidekicks-agents/src/lib.rs | 1 |
| crates/sidekicks-agents/src/manager.rs | 1 |
| crates/sidekicks-agents/src/registry.rs | 1 |
| crates/sidekicks-agents/tests/common/mod.rs | 1 |
| crates/sidekicks-agents/tests/manager.rs | 1 |
| crates/sidekicks-agents/tests/real_processes.rs | 1 |
| crates/sidekicks-agents/tests/shutdown.rs | 1 |
| crates/sidekicks-app/src/conversation/demo.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 1024 | +188 |
| classes | 164 | +23 |
| fields | 394 | +51 |
| cyclo | 1387 | +245 |
| complex | 716 | +135 |
| lcom | 70 | +8 |
| lines | 21265 | +3952 |
| loc | 19368 | +3614 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 43 | 38 | 442 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-agents/src/manager.rs | 23 | 35 | 406 |
| crates/sidekicks-config/src/watch.rs | 21 | 23 | 170 |
| crates/sidekicks-acp/examples/acp_check.rs | 20 | 28 | 202 |
| crates/sidekicks-ui/src/theme/tests.rs | 20 | 12 | 104 |
| crates/sidekicks-channels/src/message.rs | 19 | 36 | 423 |
| crates/sidekicks-config/src/catalogue.rs | 19 | 97 | 349 |
| crates/sidekicks-acp/src/connection.rs | 18 | 24 | 330 |
| crates/sidekicks-config/src/login_path.rs | 18 | 24 | 158 |
| crates/sidekicks-agents/src/registry.rs | 17 | 47 | 306 |
| crates/sidekicks-config/src/rules.rs | 16 | 23 | 172 |
| crates/sidekicks-app/src/conversation/scripted.rs | 15 | 27 | 343 |
| crates/sidekicks-config/src/locate.rs | 15 | 19 | 157 |
| crates/sidekicks-config/src/edit.rs | 14 | 31 | 255 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 27 | 2026-12-06T01:07:26Z | 0 | 0 | 0 | 391 | PASS |
| 28 | 2026-12-06T01:13:38Z | 0 | 0 | 0 | 398 | PASS |
| 29 | 2026-12-06T01:18:57Z | 0 | 0 | 0 | 398 | PASS |
| 30 | 2026-12-06T01:22:15Z | 0 | 0 | 0 | 480 | PASS |
| 31 | 2026-12-06T01:35:39Z | 0 | 0 | 0 | 498 | PASS |
| 32 | 2026-12-06T09:22:01Z | 0 | 0 | 0 | 615 | PASS |
| 31 | 2026-12-06T03:14:38Z | 0 | 0 | 0 | 553 | PASS |
| 32 | 2026-12-06T04:25:46Z | 0 | 0 | 2 | 581 | FAIL |
| 33 | 2026-12-06T04:29:00Z | 0 | 0 | 0 | 581 | PASS |
| 36 | 2026-12-06T10:07:01Z | 0 | 0 | 0 | 716 | PASS |

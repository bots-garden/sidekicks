# Quality report — 2026-12-06T09:22:01Z

- **Gate**: ✅ **PASS**
- **Commit**: `a8bc07b` on `57-conversation-view`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #32 (previous: 2026-12-06T01:35:39Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 60 | +14 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 40 |
| editorconfig-checker:indent_size | 19 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-config/tests/model.rs | 9 |
| crates/sidekicks-config/src/location.rs | 4 |
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-agents/src/error.rs | 3 |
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
| crates/sidekicks-channels/src/lib.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 892 | +171 |
| classes | 149 | +23 |
| fields | 339 | +51 |
| cyclo | 1230 | +219 |
| complex | 615 | +117 |
| lcom | 60 | +9 |
| lines | 18613 | +3662 |
| loc | 16958 | +3350 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 43 | 38 | 442 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-agents/src/manager.rs | 23 | 35 | 406 |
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
| crates/sidekicks-app/src/conversation/demo.rs | 13 | 15 | 174 |
| crates/sidekicks-channels/src/event.rs | 13 | 26 | 409 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 23 | 2026-12-06T00:42:12Z | 0 | 0 | 0 | 346 | PASS |
| 24 | 2026-12-06T00:49:29Z | 0 | 0 | 0 | 348 | PASS |
| 25 | 2026-12-06T00:53:27Z | 0 | 0 | 0 | 350 | PASS |
| 26 | 2026-12-06T01:03:27Z | 0 | 0 | 0 | 350 | PASS |
| 27 | 2026-12-06T01:07:26Z | 0 | 0 | 0 | 391 | PASS |
| 28 | 2026-12-06T01:13:38Z | 0 | 0 | 0 | 398 | PASS |
| 29 | 2026-12-06T01:18:57Z | 0 | 0 | 0 | 398 | PASS |
| 30 | 2026-12-06T01:22:15Z | 0 | 0 | 0 | 480 | PASS |
| 31 | 2026-12-06T01:35:39Z | 0 | 0 | 0 | 498 | PASS |
| 32 | 2026-12-06T09:22:01Z | 0 | 0 | 0 | 615 | PASS |

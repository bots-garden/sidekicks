# Quality report — 2026-12-06T17:11:32Z

- **Gate**: ✅ **PASS**
- **Commit**: `5253ae9` on `61-permission-cards`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #50 (previous: 2026-12-06T15:59:33Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 94 | +2 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 70 |
| editorconfig-checker:indent_size | 23 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-config/tests/model.rs | 9 |
| crates/sidekicks-config/src/location.rs | 4 |
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-agents/src/error.rs | 3 |
| crates/sidekicks-app/tests/agents.rs | 3 |
| crates/sidekicks-app/tests/config.rs | 3 |
| crates/sidekicks-app/src/conversation/demo.rs | 2 |
| crates/sidekicks-acp/src/connection.rs | 1 |
| crates/sidekicks-acp/src/diff.rs | 1 |
| crates/sidekicks-acp/src/lib.rs | 1 |
| crates/sidekicks-acp/src/waits.rs | 1 |
| crates/sidekicks-agents/src/lib.rs | 1 |
| crates/sidekicks-agents/src/manager.rs | 1 |
| crates/sidekicks-agents/src/registry.rs | 1 |
| crates/sidekicks-agents/tests/common/mod.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 1348 | +66 |
| classes | 193 | +2 |
| fields | 454 | +7 |
| cyclo | 1923 | +117 |
| complex | 1003 | +61 |
| lcom | 80 | ±0 |
| lines | 27914 | +1413 |
| loc | 25493 | +1321 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 43 | 38 | 442 |
| crates/sidekicks-ui/src/markdown/read.rs | 33 | 44 | 145 |
| crates/sidekicks-app/src/conversation/demo.rs | 32 | 44 | 495 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-ui/src/markdown/highlight.rs | 24 | 40 | 237 |
| crates/sidekicks-agents/src/manager.rs | 23 | 35 | 406 |
| crates/sidekicks-ui/src/theme/tests.rs | 23 | 14 | 117 |
| crates/sidekicks-config/src/watch.rs | 21 | 23 | 170 |
| crates/sidekicks-acp/examples/acp_check.rs | 20 | 28 | 202 |
| crates/sidekicks-app/src/conversation/scripted.rs | 20 | 35 | 459 |
| crates/sidekicks-ui/src/conversation/permission_model.rs | 20 | 48 | 313 |
| crates/sidekicks-ui/src/conversation/state.rs | 20 | 33 | 205 |
| crates/sidekicks-acp/src/diff.rs | 19 | 27 | 235 |
| crates/sidekicks-channels/src/message.rs | 19 | 36 | 457 |
| crates/sidekicks-config/src/catalogue.rs | 19 | 97 | 349 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 41 | 2026-12-06T13:12:03Z | 0 | 0 | 0 | 761 | PASS |
| 31 | 2026-12-06T03:46:56Z | 0 | 0 | 1 | 566 | FAIL |
| 32 | 2026-12-06T04:13:10Z | 0 | 0 | 0 | 566 | PASS |
| 33 | 2026-12-06T09:21:32Z | 0 | 0 | 1 | 637 | FAIL |
| 34 | 2026-12-06T10:13:25Z | 0 | 0 | 0 | 637 | PASS |
| 35 | 2026-12-06T13:52:49Z | 0 | 0 | 0 | 672 | PASS |
| 47 | 2026-12-06T14:11:15Z | 0 | 0 | 0 | 867 | PASS |
| 48 | 2026-12-06T15:02:27Z | 0 | 0 | 0 | 875 | PASS |
| 49 | 2026-12-06T15:59:33Z | 0 | 0 | 0 | 942 | PASS |
| 50 | 2026-12-06T17:11:32Z | 0 | 0 | 0 | 1003 | PASS |

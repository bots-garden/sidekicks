# Quality report — 2026-12-06T19:21:38Z

- **Gate**: ✅ **PASS**
- **Commit**: `4650f3b` on `52-error-messages`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #52 (previous: 2026-12-06T19:16:57Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 98 | ±0 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 74 |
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

Total: **0** (vs previous: -2)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 1408 | -1 |
| classes | 197 | ±0 |
| fields | 458 | ±0 |
| cyclo | 2038 | -2 |
| complex | 1055 | ±0 |
| lcom | 84 | ±0 |
| lines | 29327 | -6 |
| loc | 26806 | -5 |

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
| 32 | 2026-12-06T04:13:10Z | 0 | 0 | 0 | 566 | PASS |
| 33 | 2026-12-06T09:21:32Z | 0 | 0 | 1 | 637 | FAIL |
| 34 | 2026-12-06T10:13:25Z | 0 | 0 | 0 | 637 | PASS |
| 35 | 2026-12-06T13:52:49Z | 0 | 0 | 0 | 672 | PASS |
| 47 | 2026-12-06T14:11:15Z | 0 | 0 | 0 | 867 | PASS |
| 48 | 2026-12-06T15:02:27Z | 0 | 0 | 0 | 875 | PASS |
| 49 | 2026-12-06T15:59:33Z | 0 | 0 | 0 | 942 | PASS |
| 50 | 2026-12-06T17:11:32Z | 0 | 0 | 0 | 1003 | PASS |
| 51 | 2026-12-06T19:16:57Z | 0 | 0 | 2 | 1055 | FAIL |
| 52 | 2026-12-06T19:21:38Z | 0 | 0 | 0 | 1055 | PASS |

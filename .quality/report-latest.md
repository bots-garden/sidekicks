# Quality report — 2026-12-07T05:24:58Z

- **Gate**: ✅ **PASS**
- **Commit**: `15c3bd8` on `185-demo-spawn`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #56 (previous: 2026-12-07T00:46:44Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 81 | -1 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 56 |
| editorconfig-checker:indent_size | 24 |
| shellcheck:2086 | 1 |

### Most affected files

| file | issues |
|---|---|
| crates/sidekicks-config/tests/model.rs | 8 |
| crates/sidekicks-config/src/location.rs | 4 |
| crates/sidekicks-acp/src/error.rs | 3 |
| crates/sidekicks-agents/src/error.rs | 3 |
| crates/sidekicks-app/tests/config.rs | 3 |
| crates/sidekicks-app/src/conversation/demo.rs | 2 |
| crates/sidekicks-app/tests/agents.rs | 2 |
| crates/sidekicks-agents/src/lib.rs | 1 |
| crates/sidekicks-agents/src/manager.rs | 1 |
| crates/sidekicks-agents/src/registry.rs | 1 |
| crates/sidekicks-agents/tests/common/mod.rs | 1 |
| crates/sidekicks-agents/tests/manager.rs | 1 |
| crates/sidekicks-agents/tests/real_processes.rs | 1 |
| crates/sidekicks-agents/tests/reconfigure.rs | 1 |
| crates/sidekicks-agents/tests/shutdown.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 1472 | -1 |
| classes | 205 | ±0 |
| fields | 478 | ±0 |
| cyclo | 2099 | -2 |
| complex | 1095 | -2 |
| lcom | 89 | ±0 |
| lines | 30561 | +31 |
| loc | 27926 | +24 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 43 | 38 | 442 |
| crates/sidekicks-ui/src/markdown/read.rs | 33 | 44 | 145 |
| crates/sidekicks-app/src/conversation/demo.rs | 32 | 44 | 495 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-agents/src/manager.rs | 25 | 37 | 459 |
| crates/sidekicks-ui/src/markdown/highlight.rs | 24 | 40 | 237 |
| crates/sidekicks-agents/src/registry.rs | 23 | 58 | 370 |
| crates/sidekicks-ui/src/theme/tests.rs | 23 | 14 | 117 |
| crates/sidekicks-config/src/watch.rs | 21 | 23 | 170 |
| crates/sidekicks-acp/examples/acp_check.rs | 20 | 28 | 202 |
| crates/sidekicks-app/src/conversation/scripted.rs | 20 | 35 | 459 |
| crates/sidekicks-ui/src/conversation/permission_model.rs | 20 | 48 | 313 |
| crates/sidekicks-ui/src/conversation/state.rs | 20 | 33 | 205 |
| crates/sidekicks-acp/src/diff.rs | 19 | 27 | 235 |
| crates/sidekicks-channels/src/message.rs | 19 | 36 | 457 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 47 | 2026-12-06T14:11:15Z | 0 | 0 | 0 | 867 | PASS |
| 48 | 2026-12-06T15:02:27Z | 0 | 0 | 0 | 875 | PASS |
| 49 | 2026-12-06T15:59:33Z | 0 | 0 | 0 | 942 | PASS |
| 50 | 2026-12-06T17:11:32Z | 0 | 0 | 0 | 1003 | PASS |
| 51 | 2026-12-06T19:16:57Z | 0 | 0 | 2 | 1055 | FAIL |
| 52 | 2026-12-06T19:21:38Z | 0 | 0 | 0 | 1055 | PASS |
| 53 | 2026-12-06T20:50:18Z | 0 | 0 | 2 | 1097 | FAIL |
| 54 | 2026-12-06T22:32:53Z | 0 | 0 | 0 | 1097 | PASS |
| 55 | 2026-12-07T00:46:44Z | 0 | 0 | 0 | 1097 | PASS |
| 56 | 2026-12-07T05:24:58Z | 0 | 0 | 0 | 1095 | PASS |

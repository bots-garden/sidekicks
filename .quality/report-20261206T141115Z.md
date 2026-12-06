# Quality report — 2026-12-06T14:11:15Z

- **Gate**: ✅ **PASS**
- **Commit**: `32a1fcb` on `59-code-blocks`
- **qlty**: qlty 0.675.0 linux-arm64 (3d23f9d 2026-11-30)
- **Run**: #47 (previous: 2026-12-06T13:52:49Z)

## Lint issues (`qlty check`)

| level | count | vs previous |
|---|---|---|
| note | 85 | +23 |

### Top rules

| rule | count |
|---|---|
| rustfmt:fmt | 61 |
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
| crates/sidekicks-acp/src/connection.rs | 1 |
| crates/sidekicks-acp/src/waits.rs | 1 |
| crates/sidekicks-agents/src/lib.rs | 1 |
| crates/sidekicks-agents/src/manager.rs | 1 |
| crates/sidekicks-agents/src/registry.rs | 1 |
| crates/sidekicks-agents/tests/common/mod.rs | 1 |
| crates/sidekicks-agents/tests/manager.rs | 1 |
| crates/sidekicks-agents/tests/real_processes.rs | 1 |
| crates/sidekicks-agents/tests/shutdown.rs | 1 |

## Code smells (`qlty smells`)

Total: **0** (vs previous: ±0)

_none_

## Metrics (`qlty metrics`)

| metric | total | vs previous |
|---|---|---|
| funcs | 1206 | +332 |
| classes | 187 | +44 |
| fields | 437 | +115 |
| cyclo | 1664 | +351 |
| complex | 867 | +195 |
| lcom | 79 | +22 |
| lines | 24687 | +6343 |
| loc | 22485 | +5768 |

### Most complex files

| file | complex | cyclo | loc |
|---|---|---|---|
| crates/sidekicks-testkit/tests/layering.rs | 43 | 38 | 442 |
| crates/sidekicks-ui/src/markdown/read.rs | 33 | 44 | 145 |
| crates/sidekicks-config/src/schema.rs | 28 | 49 | 261 |
| crates/sidekicks-ui/src/markdown/highlight.rs | 24 | 40 | 237 |
| crates/sidekicks-agents/src/manager.rs | 23 | 35 | 406 |
| crates/sidekicks-ui/src/theme/tests.rs | 23 | 14 | 117 |
| crates/sidekicks-config/src/watch.rs | 21 | 23 | 170 |
| crates/sidekicks-acp/examples/acp_check.rs | 20 | 28 | 202 |
| crates/sidekicks-channels/src/message.rs | 19 | 36 | 423 |
| crates/sidekicks-config/src/catalogue.rs | 19 | 97 | 349 |
| crates/sidekicks-acp/src/connection.rs | 18 | 24 | 330 |
| crates/sidekicks-config/src/login_path.rs | 18 | 24 | 158 |
| crates/sidekicks-agents/src/registry.rs | 17 | 47 | 306 |
| crates/sidekicks-ui/src/markdown/parse.rs | 17 | 26 | 234 |
| crates/sidekicks-config/src/rules.rs | 16 | 23 | 172 |

## Trend

| run | timestamp | error | warning | smells | complex | gate |
|---|---|---|---|---|---|---|
| 32 | 2026-12-06T08:13:47Z | 0 | 0 | 0 | 525 | PASS |
| 39 | 2026-12-06T11:06:14Z | 0 | 0 | 0 | 761 | PASS |
| 40 | 2026-12-06T13:11:44Z | 0 | 0 | 0 | 761 | PASS |
| 41 | 2026-12-06T13:12:03Z | 0 | 0 | 0 | 761 | PASS |
| 31 | 2026-12-06T03:46:56Z | 0 | 0 | 1 | 566 | FAIL |
| 32 | 2026-12-06T04:13:10Z | 0 | 0 | 0 | 566 | PASS |
| 33 | 2026-12-06T09:21:32Z | 0 | 0 | 1 | 637 | FAIL |
| 34 | 2026-12-06T10:13:25Z | 0 | 0 | 0 | 637 | PASS |
| 35 | 2026-12-06T13:52:49Z | 0 | 0 | 0 | 672 | PASS |
| 47 | 2026-12-06T14:11:15Z | 0 | 0 | 0 | 867 | PASS |

# Reference: the Makefile targets

The `Makefile` at the root is the single entry point for the project's commands. `make help` prints this list.

## Targets

| Target | Runs | Depends on |
| --- | --- | --- |
| `help` | Lists the targets and their descriptions. | — |
| `build` | `cargo build --workspace` | — |
| `run` | `cargo run -p sidekicks` (the binary does nothing yet). | — |
| `check` | The quality gate: every linter, then every test. | `lint`, `test` |
| `verify` | Before merging: the gate, then the qlty measurement. | `check`, `quality` |
| `ci` | On macOS only: `scripts/ci-mac.sh <PR or BRANCH>` (`make ci PR=42`, `make ci BRANCH=42-slug`). Checks the commit out in the CI worktree (`SIDEKICKS_CI_DIR`, default `~/Library/Caches/sidekicks-ci/worktree`), posts the commit status `ci/macos` = `pending`, runs `make verify`, then posts `success` or `failure` and exits with the result. Exit 2 without an argument, on another system, or without `gh`. | — |
| `quality` | `python3 .claude/skills/quality/scripts/quality_report.py --workspace . --no-install`: qlty check, smells and metrics; report in `.quality/report-latest.md`; fails when `.quality/gate.json` is not met. | — |
| `test` | Every test. | `test-rust`, `test-scripts` |
| `test-rust` | `cargo test --workspace` (unit, integration and doc tests). | — |
| `test-scripts` | `scripts/check-license-headers_test.sh` `scripts/setup-dev-env_test.sh` (the setup script on a simulated macOS and Debian, with stubbed commands) `scripts/check-docs_test.sh` and `scripts/ci-mac_test.sh` (stubbed `uname`, `gh`, `git`, `make`). | — |
| `lint` | Every linter. | `fmt-check`, `clippy`, `lint-headers`, `lint-docs`, `deny` |
| `fmt` | `cargo fmt --all` | — |
| `fmt-check` | `cargo fmt --all --check` | — |
| `clippy` | `cargo clippy --workspace --all-targets -- -D warnings` | — |
| `lint-headers` | `scripts/check-license-headers.sh` | — |
| `lint-docs` | `scripts/check-docs.sh`: same number of pages per Diátaxis folder in `docs/en` and `docs/fr`, no link to the other language, every page listed in its language's `README.md`. | — |
| `deny` | `cargo deny check` (advisories, licences, duplicate versions, sources; configured by `deny.toml`). | — |

The variable `CARGO` (default `cargo`) selects the cargo binary. Scripts are run through `bash`, so a missing executable bit does not break a target.

## Configuration files

| File | Role |
| --- | --- |
| `Cargo.toml` | The workspace: members (`crates/*`), shared package fields, shared dependencies, lints (`[workspace.lints]`). `spikes/` is excluded. |
| `rust-toolchain.toml` | Rust 1.99.0 with `rustfmt` and `clippy` (read by rustup). |
| `rustfmt.toml` | Formatting: edition 2024, width 100. |
| `deny.toml` | cargo-deny: allowed licences (`MIT`, `Apache-2.0`, `Unicode-3.0`, `Zlib`), allowed sources (crates.io only today). |
| `.editorconfig` | UTF-8, LF, final newline; 4 spaces in Rust and TOML, 2 in shell, YAML and JSON, tabs in the Makefile. |
| `.qlty/qlty.toml` | qlty plugins (bandit, clippy, editorconfig-checker, osv-scanner, radarlint-python, ripgrep, ruff, rustfmt, shellcheck, trufflehog) and exclusions: qlty's defaults plus `.claude/**` (kit files), `git.sh` (the owner's script) and `spikes/**` (throwaway probes), each with the findings it hides written next to it. |
| `.quality/gate.json` | qlty thresholds: `max_error` 0, `max_warning` 0, `max_smells` 0, `max_file_complexity` 60; notes and total complexity not limited. |
| `.quality/` | Reports (`report-<time>.md`, `report-latest.md`) and `history.jsonl`, one line per run (committed, so the trend survives a new sandbox). |

## Lints

Set once in `[workspace.lints]` of the root `Cargo.toml` and inherited by every crate (`[lints] workspace = true`). Since clippy runs with `-D warnings`, every `warn` fails the gate.

| Group | Lints |
| --- | --- |
| rustc | `unsafe_code` = forbid; `missing_docs`, `unreachable_pub` = warn |
| clippy | `all`, `pedantic` = warn (`module_name_repetitions` allowed); `dbg_macro`, `todo`, `unimplemented`, `print_stdout`, `print_stderr` = warn |

## The licence header

Every hand-written source file carries this line within its first three lines, with the comment syntax of the file:

```text
// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
```

| Checked | Not checked |
| --- | --- |
| Files git knows (tracked, or new and not ignored) ending in `.rs`, `.sh`, `.py`, `.toml`, `.yml`, `.yaml`, plus `Makefile` and `.editorconfig` | `Cargo.lock`, `spikes/`, `agents/`, `*/fixtures/*`, `*/testdata/*`, `sbxenv.*.yaml`, `git.sh`, `.claude/`, `.memory/`, `.quality/`, `.qlty/` |

`scripts/check-license-headers.sh [root]` exits 0 and prints `licence headers: ok`, or exits 1 and prints `missing licence header: <file>` for each file.

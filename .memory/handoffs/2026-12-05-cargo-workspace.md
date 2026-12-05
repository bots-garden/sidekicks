# Handoff — 2026-12-05 — #23 Cargo workspace (and #26 licence)

## State
- Branch `23-cargo-workspace` (from `21-async-runtime-spike`, whole chain unpushed). #23 is implemented and `make check` is green; its criteria are ticked on GitHub, it closes with the PR. #26 is closed (MIT, owner's name, header + check).
- Workspace, layers, Makefile, lints, deny config: see `summary.md` (first bullet of "State of the repo").

## Next steps
1. ~~#27~~ done on `27-quality-gate` (gate PASS, exclusions `.claude/**`, `git.sh`, `spikes/**` agreed). Old note kept for the record — commit `.qlty/qlty.toml` (default `qlty init` picks trufflehog, ruff, shellcheck, rustfmt, ripgrep, editorconfig-checker, bandit, clippy, osv-scanner, radarlint-python). All current findings are in `.claude/` (kit: drawio generator, quality scripts), `git.sh`, `.vscode/`. Ask the owner whether to exclude `.claude/` (the quality skill allows a kit exclusion only with the owner's agreement and the hidden findings written next to it) or fix the kit files; `git.sh` is the owner's. `osv-scanner` needs `api.osv.dev` allowed. Then add qlty to `make verify`.
2. #25 (events, seed `spikes/async-probe`): first tokio in the workspace — add the "only the binary builds the runtime" check the layering test cannot do (e.g. a test that `sidekicks-*` domain manifests never ask for `rt`/`rt-multi-thread`).
3. #28 (testkit, seed `spikes/acp-probe`), then #45/#39.
4. When zgui enters: add its three git repos to `allow-git` in `deny.toml`.

## Open questions / blockers
- PRs #122-#134 are merged into `main`. The commit with this note is on local `main`, **not pushed** (no direct push to `main` without the owner's go; it can ride with the next PR).
- Roadmap view: owner does not see the milestone markers. Check in the UI: view menu → Markers → Milestone; Date fields → Start date / Target date. To let Claude inspect the Project: on the host `gh auth refresh -s project` then `sbx secret set github --sandbox sidekicks-opus -t "$(gh auth token)"`.
- Pushing / PRs: the owner decides; the chain of local branches should become one PR per ticket.
- Project board: this sandbox's `gh` token lacks `read:project`, so #23/#26 statuses were not moved (owner: `gh auth refresh -s project` on the host, or move them in the UI).
- #18 and #120 closed later the same day (ADR 0002 accepted for macOS; setup script tests). Still waiting from the 2026-12-04 handoff: the #96/#97/#31 moves out of v1.0.0 / to #121.

## Watch out for
- Stacked PRs: never `gh pr merge --delete-branch` while another PR is based on that branch (GitHub closes it); retarget to `main` first. Never check out an old commit on this mount: `sbxenv.opus.yaml` is a busy bind mount and git cannot unlink it (use `git update-ref` + `git reset --mixed`).
- File modes on this checkout get reset (`sed -i`, kDrive sync): run scripts through `bash` or `chmod +x scripts/*.sh` after editing.
- `rust-toolchain.toml` pins 1.99.0; this sandbox has no rustup (system Rust 1.99.0), the Mac has rustup.
- cargo-deny prints `license-not-encountered` warnings for MIT/Apache-2.0/Unicode-3.0 (no runtime third-party crate yet): harmless, they go away as dependencies arrive.
- The layering test uses `--offline`: after adding a dependency, build once (to download it) before the test can read the graph.

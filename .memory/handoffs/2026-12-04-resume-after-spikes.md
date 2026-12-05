# Handoff — 2026-12-04, end of day — where to resume after the spikes

Written because the owner is leaving and stopping the sandbox. Read `summary.md` first; this file says what to do next and what is waiting on the owner.

## State
- Branch `21-async-runtime-spike` (HEAD `021eade`) carries **everything**: all the local branches are stacked in one chain, `chore/project-setup` → `chore/mini-me-scope` → `19-acp-spike` → `chore/sandbox-network-doc` → `chore/sbx-only-scope` → `22-yaml-spike` → `18-zgui-theme-experiment` → `120-setup-script-macos` → `20-store-spike` → `21-async-runtime-spike`. **Nothing has been pushed** (`main` = `b93b360`, the initial commit). The owner's untracked `agents/` is never staged: always `git add` explicit paths.
- Spikes #19 (ACP), #20 (store: redb), #21 (async: tokio owned by the binary), #22 (YAML) are **closed** with ADRs 0003-0006 accepted. **#18 (zgui) is still open**: ADR 0002 is *proposed*, macOS verified, Windows/Linux deferred after v1.0.0 (#121). `spikes/{zgui,acp,yaml,store,async}-probe` are kept as seeds (see summary), each deleted by the issue that consumes it.

## Resume here
1. **#23 — Cargo workspace + Makefile** (depends on #18 and #21 in the issue; propose to the owner to treat #18 as not blocking, since ADR 0002 is verified on the target platform). Crates and rules: CLAUDE.md table; tokio only built by the binary (ADR 0006 rule 7); redb in `sidekicks-store` (ADR 0005). The licence-header criterion waits on **#26** (owner's licence decision): propose doing #23 without it and leaving that criterion open. Branch name `23-cargo-workspace`.
2. **#27 — quality gate** right after #23 (`make check` + qlty). Findings of a try on a scratch copy of `store-probe` (nothing written in the repo): qlty 0.675.0 works on Rust; `qlty init` picks `clippy`, `osv-scanner`, `trufflehog`, `ripgrep` (no rustfmt/cargo-deny plugin, those stay in `make check`); clippy, trufflehog, ripgrep and `qlty metrics` pass; **`osv-scanner` is blocked by the sandbox firewall: it needs `api.osv.dev`** (a pending approval exists; owner runs `sbx policy approval ls`, or `sbx policy allow network --sandbox sidekicks-sonnet api.osv.dev`). Never disable the plugin to get a green run; add the host to `docs/en/how-to/set-up-the-development-sandbox.md` (+ FR) in #27.
3. Then #25 (events, seed `spikes/async-probe`), #28 (testkit, seed `spikes/acp-probe` fake agent), #45/#39 as the issues say.

## Waiting on the owner
- **#120** (macOS setup script): the owner ran it on the Mac ("everything is in place"); criteria macOS path, Linux unchanged and how-to ticked. Still open: `--check` reporting of missing items and the blocked-registry message (only stub-tested, failure paths not reproduced on the Mac) and the definition of done (`make check`). Owner to decide whether to close it on the stub evidence; needs a PR (`Closes #120`) since nothing is pushed.
- **ADR 0002** acceptance (needs Windows/Linux, or a decision to accept on macOS only) and closing #18.
- **#26** licence question; the 31 December deadline realism; Project views (Board, Table by milestone, Epics) not created in the UI; stale Start/Target dates of #88/#93 to clear in the UI.
- **Not done, awaiting the owner's go**: move #96 (Windows packages) and #97 (Linux packages) out of v1.0.0, adjust #31 (CI on three OSes, v0.2.0) and #18's criteria after the macOS-only decision.
- Pushing: the owner decides when (`./git.sh` is theirs); the long chain should be split or squashed into PRs at that point, one per ticket (`Closes #N`).

## Watch out for
- Linux dev sandbox: no window can open (no compositor/GPU); headless testkits only. The owner tests windows on the Mac.
- `spikes/acp-probe` needs `cargo build --bin fake_agent` before the `async-probe` tests.
- Save measurement output to files (the first store numbers were lost); `bc` is not installed.
- zgui draws black text unless an element sets `color`/`background` (hit twice: #18 and the async probe window); set colours from theme tokens.
- Test guides are not edited after the fact: a new `test-<date>-<time>-…` file (EN + FR), indexed in `docs/*/README.md`; latest: `test-2026-12-04-1900-…` (async probe).
- The scratchpad of this sandbox (measurement outputs, qlty scratch copy) disappears with it; nothing in it is needed.

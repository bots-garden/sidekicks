# Handoff — 2026-12-04 — planning of the Rust port and GitHub setup

## State
Planning is done and on GitHub; no code exists. Read `summary.md` for the tracking layout. The first real work is the five spikes (#18 zgui, #19 ACP library, #20 store, #21 async runtime, #22 YAML), then #23 (Cargo workspace), #24 (ADRs), #27 (quality gate), #28 (testkit).

## In flight / waiting on the user
- **GitHub Project #4 exists and is filled**; remaining by hand in the UI: create the views (Board, Table grouped by Milestone, Epics table filtered on `label:epic`). Milestones have target dates (v1.0.0 = 2026-12-31, see summary); no dates on issues.
- **`sbxenv.sonnet.yaml` could not be edited** (read-only mount). Add the comment block that is in `sbxenv.opus.yaml` above `kits:` if wanted.
- Licence decision (#26); nothing was committed or pushed: the user decides when (`./git.sh` is theirs).

## Work in flight: issue #18 (zgui spike), branch `18-zgui-spike`
Probe, ADR 0002 and the #18 comment are done and committed on the branch. **macOS was run on 2026-12-04** (results in ADR 0002 decision 7 and in a comment on #18; probe fixes on local branch `18-zgui-theme-experiment`, commits `0c793b7`, `c3990e0`, `730f410`, not pushed; `PROBE_SCHEME`/`PROBE_WINDOW` env vars). **Still waiting for the owner**: Windows and a Linux desktop; then flip ADR 0002 to *accepted*, close #18, delete `spikes/zgui-probe`, and move #23/#21 (they depend on #18) to Ready. A real window cannot open in this sandbox (GPU), see summary.
mini-me is now apart (milestone v1.1.0, epic #118): see summary. Branch `chore/mini-me-scope` carries the doc changes, not pushed. Before #32, read the mini-me config keys from the Go `internal/config`.
## Work in flight: issue #19 (ACP spike), branch `19-acp-spike`
Probe and ADR 0003 are committed (decision 2 revised after the sbx-only scope). **Waiting for the owner**: run `spikes/acp-probe` against the demo agents with `sbx exec -i <sandbox> <program>` (commands in the latest #19 comment); also answer the open config question (summary) and report in #19; then flip ADR 0003 to *accepted*, close #19, delete `spikes/acp-probe` (its fake agent moves to #28), and move #39 to Ready if #28 allows.
## Done: issue #22 (YAML spike)
ADR 0004 accepted by the owner and #22 closed (Project: Done). `spikes/yaml-probe` stays until #32, #33 and #35 have used it; delete it in the last of them. #32 still depends on #23.
Also open: #117 (study how to simplify the local CI), Ready.

## Next steps
1. Run `scripts/setup-dev-env.sh` in a fresh sandbox, then start #18 (zgui spike): the probe lives only in the old scratchpad, recreate it (git dependency on zortax/zgui, a `column { "hello" }` view).
2. Spikes #19-#22 in any order; each ends in an ADR or an issue comment and adjusts the follow-up issues.
3. #23 Cargo workspace + `Makefile` (`check`, `verify`…), then update `.memory/summary.md` commands (the Makefile does not exist yet; CLAUDE.md says so).

## Watch out for
- zgui is pre-1.0 and pinned to nothing yet: pin the revision in #18's ADR.
- The plan script (`plan.py`/`create.py`) was in the scratchpad and is gone after cleanup; GitHub is the source of truth. Issue numbers: epics 1-17, planned issues 18-115, dev kit 116.
- The sandbox had no C compiler at first (`cc` missing): `build-essential` was installed by hand with apt (not persisted across sandbox recreation) — run `scripts/setup-dev-env.sh`.
- The original Go repo is only reachable after a firewall approval for git.rickub.com / rickub.com; clone it outside the repo.
- Real agent tests (`mm`) must never run more than two agents at once.

## Done: issue #20 (history store spike), branch `20-store-spike`
ADR 0005 accepted by the owner (redb, no Go-history import); #20 closed, #67 closed not planned, #65 updated. `spikes/store-probe` stays until #65 ports its kill test and trait, then #65 deletes it. Remaining spike: #21 (async runtime), only with the owner's go. Traps: save measurement output to files; `bc` is absent; the branch chain is long and all local (… → `120-setup-script-macos` → `20-store-spike`), nothing pushed.

## Work in flight: issue #21 (async runtime spike), branch `21-async-runtime-spike`
Probe `spikes/async-probe` and ADR 0006 (proposed) committed. **Waiting for the owner**: run guide `test-2026-12-04-1900-…` on the Mac (`cargo run --release --bin window`: idle window redraw, `RATE=5000`, close flow) and report in #21; then accept ADR 0006, close #21, then #23 (Cargo workspace) can start (it depended on #18/#21; #18 is still open: ADR 0002 proposed, Windows/Linux deferred to #121). Trap: `spikes/acp-probe` must have `fake_agent` built (`cargo build --bin fake_agent`) before the async-probe tests.

# Summary

## What this is
Port to **Rust** of the Go project `bots-garden/sidekicks` (original: https://git.rickub.com/bots-garden/sidekicks.git).
GUI built with **zgui** (https://zgui.zortax.de, https://github.com/zortax/zgui; component gallery:
https://github.com/zortax/zgui-gallery). Task brief: `prompt.init.md`.

## Decisions in force (from `prompt.init.md`)
- Tracking lives on GitHub (issues, labels, milestones, projects, releases) at https://github.com/bots-garden/sidekicks — not in `.tickets/`.
- Everything written in English (tickets, docs, skills), even when the request is given in French.
- Minimum dev workflow: create a ticket -> implement from that ticket -> follow `methodical-dev`.
- `issuespec` skill to be rewritten for GitHub; `quality` skill adapted to Rust; `sbxenv.*.yaml` to install what the quality gate needs; other skills + CLAUDE.md updated; README explains the app.

## State of the repo
- No application code yet; no Cargo workspace (only the throwaway `spikes/zgui-probe`). Branches: `chore/project-setup` (committed once, not pushed) then `18-zgui-spike` on top of it. Untracked/uncommitted: `.claude/`, `.memory/`, `.gitignore`, `.vscode/`, `git.sh`, `sbxenv.*.yaml`, `scripts/`, modified `README.md`. Nothing has been committed or pushed by Claude.
- `.claude/CLAUDE.md` (project rules, planned crate layout, commands) and `README.md` rewritten for the Rust port. Licence is still MIT (open question: issue #26).
- Skills: `zgui`, `zgui-ui` imported from zortax/zgui-skills; `issuespec` rewritten for GitHub (`gh`); `quality` adapted to Rust (`make check` + qlty, section 1b); `methodical-dev` now starts from a GitHub issue; short "In this project" sections appended to `diataxis-doc` and `drawio-fancy-diagram`.
- `scripts/setup-dev-env.sh [--check]` installs the C toolchain, zgui system libraries, cargo-deny, cargo-nextest and qlty (an sbxenv file cannot run commands; keys known: schemaVersion, name, agent, workspace, additionalWorkspaces, kits, env, bindings, sandboxOptions). `sbxenv.opus.yaml` documents it in comments; **`sbxenv.sonnet.yaml` is mounted read-only in the sandbox**, so it was not updated.
- Original Go project (v1.7.0) cloned for study only in the session scratchpad (git.rickub.com is reachable once approved). Its facts: ~21k lines of Go + 12k of Svelte/TS, ADRs 0001-0007, config format in `docs/en/reference/configuration.md`, 129 YAML tickets in `.tickets/`.

## GitHub tracking (bots-garden/sidekicks, private)
- 116 issues: 17 epics (`epic` label, `Epic: …`, issues attached as **sub-issues** through `POST /issues/{epic}/sub_issues`), 98 planned issues + #116 (dev kit), all in English, 8 milestones: `v0.1.0 · Walking skeleton`, `v0.2.0 · Talk to one agent`, `v0.3.0 · Channels & multi-agent`, `v0.4.0 · Agent workspaces`, `v0.5.0 · Agent creation & lifecycle`, `v0.6.0 · Polish & parity`, `v1.0.0 · Release`, `Post-1.0 · Ideas`. Epics 1-17 have no milestone; each milestone has a `Publish version X.Y.Z` release issue.
- Labels: type (`epic`, `spike`, `release`, `chore`, plus GitHub's `enhancement`/`bug`/`documentation`/`question`), `priority: high|medium|low`, `area: …` (16 areas).
- Spikes first: #18 zgui, #19 ACP library, #20 store, #21 async runtime, #22 YAML; then #23 Cargo workspace, #24 ADRs, #25 events, #27 quality gate, #28 testkit, #26 licence question.
- **No GitHub Release or tag exists** (none should until v0.1.0); "releases" are milestones + release issues.
- GitHub Project `Sidekicks` = https://github.com/orgs/bots-garden/projects/4 (org project #4, linked to the repo; the old projects 1-3 of the org were deleted at the user's request). All 116 issues are in it. Status field: Backlog · Ready · In progress · In review · Done (Ready = every `Depends on` issue closed; initially the v0.1.0 issues with no dependency, i.e. #18-#22 spikes, #26 licence question, #116 dev kit). **Dates on milestones only** (set 2026-12-04 by extrapolating back from the owner's one fixed constraint, v1.0.0 by 2026-12-31): v0.1.0 12-09, v0.2.0 12-15, v0.3.0 12-18, v0.4.0 12-22, v0.5.0 12-25, v0.6.0 12-28, v1.0.0 12-31, Post-1.0 none; issues have the org-level **issue fields** `Start date` / `Target date` (written with the GraphQL mutation `updateIssueFieldValue`, not `gh project item-edit`; `gh project item-list` does not show them; ids in the `issuespec` skill) (estimated 2026-12-04 from `Depends on` levels inside each milestone window; epics span their sub-issues; release issues = milestone date; Post-1.0 undated). Issue #56 (memory pressure) was moved from v0.6.0 to v0.5.0 because #93 depends on it: no dependency may point at a later milestone. Views cannot be created through the API: Board / Roadmap (milestone markers) / Epics table are to be created by hand in the UI. The token now has the `project` scope.

## Findings
- **zgui decisions (ADR `docs/adr/0002-ui-stack.md`, status *proposed*, branch `18-zgui-spike`, issue #18 still open):** depend on zgui from git with **no `rev`** (zgui-editor and zgui-terminal are git-only and depend on zgui's default branch; any other source links two incompatible copies), pinned by the committed `Cargo.lock` (probe: zgui `b985e192`, editor `4dc57486`, terminal `874c8d2f`); **stable Rust** (builds and tests on 1.99.0; zgui `rust-version` 1.90; the nightly pin in zgui's repo is for its own development); a bump is its own change (`cargo update -p zgui`).
- **Verified headless in the sandbox** with `spikes/zgui-probe` (own workspace, 3 passing tests, `cargo test -- --test-threads=1`): ThemeProvider+Card+Button, zgui-editor with a language, zgui-terminal over a real PTY, via `zgui-testkit-view`. No Markdown component in zgui (build with pulldown-cmark, #58); no native file dialog (use a crate like `rfd`); SVG exists (`zgui-svg`), multi-window exists.
- **A real window cannot open in this sandbox**: with `WAYLAND_DISPLAY=wayland-0` set and no compositor zgui picks Wayland and fails ("no wayland display"); with `ZGUI_PLATFORM=winit` under Xvfb it reaches the GPU and fails with `GpuUnavailable` (lavapipe "Failed to detect any valid GPUs", llvmpipe-GL rejected for the X11 surface). The owner must run `cd spikes/zgui-probe && cargo run` on macOS, Windows and a Linux desktop and report in #18. Tools installed by hand in this sandbox for that attempt: xvfb, mesa-vulkan-drivers, imagemagick, xdotool (not in `setup-dev-env.sh`).
- zgui builds on stable once `build-essential pkg-config libfontconfig-dev` and the library set in `scripts/setup-dev-env.sh` are installed; the minimal subset is not determined.
- Crates.io is reachable (sparse index); `agent-client-protocol` 5.6.1 exists (its ACP protocol version support is for spike #19). The crates.io API host returns 403, the index does not. `zgui`, `zgui-ui`, `zgui-ui-tokens`, testkits are on crates.io (0.1.0); `zgui-editor` and `zgui-terminal` are not.
- qlty, cargo-deny, cargo-nextest were not installed and not run; no qlty measurement exists yet.

## Not yet established
- Everything the other spikes decide: ACP crate and protocol version, store engine, async model, YAML editing crate, packaging tool, Mermaid rendering, Markdown rendering on zgui.
- Whether the Go histories (Pebble) are imported (spike #20) and the licence of the port (#26).
- Whether the Project views (Board, Roadmap, Epics) have been created in the UI; whether the 31 December deadline is realistic (about 27 days for 93 issues before v1.0.0, macOS signing/notarization and Windows tests need the owner's accounts and machines).
- Whether the zgui probe opens a window on macOS, Windows and Linux desktop (owner to run it, #18); native file dialog, file drop, `Resizable`/`Command` in a Sidekicks-like layout.

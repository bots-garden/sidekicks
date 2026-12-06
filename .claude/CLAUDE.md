# Sidekicks — the Rust port

**What this project is.** Sidekicks is a desktop application to talk with AI agents in channels, for people who are not developers. Agents are reached through the Agent Client Protocol (ACP), so any ACP agent can join. This repository is the **port to Rust** of the Go + Wails + Svelte application (original, version 1.7.0: https://git.rickub.com/bots-garden/sidekicks). The interface is built with **zgui** (https://zgui.zortax.de, https://github.com/zortax/zgui) and its component library `zgui-ui` (examples: https://github.com/zortax/zgui-gallery). The goal is behavioural parity with 1.7.0, then v1.0.0. The brief is `prompt.init.md`; the README explains the application.

## Rules of this project

1. **Everything is in English**: issues, pull requests, commits, code, comments, ADRs, skills, this file. The user often writes in French; answer in the user's language in conversation, but **write every artifact in English** — a ticket described in French is created in English.
2. **Tracking is on GitHub** (`bots-garden/sidekicks`): issues, labels, milestones (= releases), epics (parent issues with sub-issues), the GitHub Project and releases. There is no `.tickets/` folder. Use the `issuespec` skill for anything about tickets.
3. **Minimum workflow**: create a ticket → implement from that ticket → follow `methodical-dev`. No ticket, no work. Branch `<number>-<slug>`, commits end with `Refs #N`, the pull request says `Closes #N`.
4. **The quality gate is mandatory**: `make check` (fmt, clippy `-D warnings`, tests, cargo-deny) and the `quality` skill (qlty). Never weaken it (see below) A pull request is merged only once its last commit has the status `ci/macos` = `success`, posted by `make ci PR=<n>` on the owner's Mac (ADR 0012: no hosted CI): after the gate passes in the sandbox, ask the owner to run it, and merge after it is green.
5. **The original Go project is the behavioural reference, not a template.** Read what a feature does there, then write idiomatic Rust. The configuration file format is **unchanged** (a Go-era configuration loads as is).
6. **Documentation is bilingual** (`docs/en`, `docs/fr`, Diátaxis, `diataxis-doc` skill); ADRs are English only. Docs are part of every feature: before a change is done, (a) each user-facing or developer-facing behaviour has its page in the right quadrant, in **both** languages; (b) the new pages are listed in `docs/en/README.md` and `docs/fr/README.md`; (c) links stay inside one language; (d) `make lint-docs` passes (it checks b, c and the page counts per quadrant). Every text a person reads in the interface is a key of `sidekicks_ui::i18n::Text` with its English and French texts, added with the feature that shows it (`docs/en/reference/interface-language.md`).
7. **Check the sandbox before building.** Before the first `cargo` command of a session, run `scripts/setup-dev-env.sh --check`; if it reports something missing, run `scripts/setup-dev-env.sh` (it uses `sudo apt-get` and `cargo install`; if the network blocks a host, tell the user which one — the full list of hosts to allow and the `sbx policy allow network` command are in `docs/en/how-to/set-up-the-development-sandbox.md`). Do not work around a missing linker or library by other means, and do not run it when nothing is missing.
8. **mini-me is handled apart.** The core product depends on nothing specific to the mini-me agent: it is an ordinary ACP agent, added through the configuration, and a Go-era configuration that declares one must load as is (strict parsing accepts its keys). Its creation assistant, its `org.mini-me/tools` protocol and its skills layout live in epic #118, milestone `v1.1.0 · mini-me`, after 1.0.0. Do not add mini-me special cases to the core crates.
9. **Only agents that run in `sbx` sandboxes are handled** (decided 2026-12-04): described by an `sbxenv.yaml`, created and removed with `sbx env create/rm --force <folder>`, reached with `sbx env exec -i <folder> -- <program>` (the sandbox is found from the `sbxenv.yaml` of `<folder>`; `sbx env` is documented by Docker as experimental). The demo agents are in `agents/`; the programs are `claude-agent-acp`, `agy acp`, `codex-acp` and `mm --acp` (`mm` must start in its folder, where it reads `.mm/agent.yaml`: that is `-w <folder>` of `sbx env exec`, `AgentCommand::sbx_in`, not an option of `mm`). Local agents and Docker container agents are out of scope: no `docker` code, no local-process runtime. A Go-era configuration that declares one (`runtime.type` `local`, which is also the default when `runtime` is absent, or `container`) still loads: that agent is shown in the `error` state with a clear message, and its entry is never dropped or rewritten when the configuration is saved.
10. **When the owner has something to do, say it unmistakably** (asked by the owner on 2026-12-06). End the message with a separate block that stands out: a heading such as `## 🚨 Action needed on your Mac 🍏`, coloured lines (a ` ```diff ` block whose `+` lines show green and `-` lines red, or emoji markers 🟢 🟡 🔴), then numbered steps saying exactly what to run, where (Mac terminal, which folder), in which order, how long it takes, what success looks like (e.g. `ci: … passed — status ci/macos = success`) and what to send back if it fails. Every command is in a copyable code block. When nothing is needed from the owner, say so in one line (`✅ Nothing to do on your side`). This block is in the owner's language, like the rest of the conversation. **Report progress every 15 minutes during any long work** (sub-agents, builds, CI waits, multi-issue runs: schedule it at the start with a recurring job, e.g. `CronCreate` `4,19,34,49 * * * *`, and stop it when the work ends), and also at each merge, each finished sub-agent and each blocker: a short status with 🟢 done / 🟡 in progress / 🔴 blocked lines, then either the action block or the "nothing to do" line.
11. Creating things on GitHub (issues in bulk, tags, releases) and pushing are outward-facing: do them when asked, or when the workflow of the task plainly calls for them; show a plan before a batch.

## Architecture

A Cargo workspace that mirrors the Go packages, so the domain logic is testable without a window. Dependencies point downwards only; **domain crates never import zgui**.

| Crate | Role |
| --- | --- |
| `sidekicks` | The binary: flags, zgui application, window. No logic. |
| `sidekicks-ui` | zgui views: shell, panels, conversation, agent view, assistants. |
| `sidekicks-app` | Services between the interface and the domain; turns errors into messages for people. |
| `sidekicks-channels` | Channels, routing (`/agent:cmd` > mentions > last speaker), sessions, unseen context, queue. |
| `sidekicks-agents` | Agent processes: lazy start, limit, idle stop, states, logs. |
| `sidekicks-acp` | ACP client over stdio; library types never leave this crate. |
| `sidekicks-store` | History: channels, members, messages. |
| `sidekicks-workspace` | An agent's folder (the host folder its sbx sandbox mounts) and its terminals (`sbx env exec -it`). |
| `sidekicks-lifecycle`, `sidekicks-creator`, `sidekicks-sbxcreate` | Sandbox lifecycle (`sbx env create/rm`) and the creation assistants. |
| `sidekicks-config`, `sidekicks-events` | Configuration (load, validate, save, watch) and the event bus. |
| `sidekicks-testkit` | Fake ACP agent, in-memory fakes, fixtures. |

Status: the workspace exists (issue #23): the crates are in `crates/`, still empty. Their layers are in `LAYERS` of `crates/sidekicks-testkit/tests/layering.rs`, a test that fails on an upward dependency, an unplaced crate, the testkit outside dev-dependencies, or zgui reached outside `sidekicks-ui`/`sidekicks`. Adding or re-wiring a crate changes that table, `docs/{en,fr}/explanation/architecture.md` and the crate diagram (`docs/diagrams/crates.*`, generated by `.claude/skills/drawio-fancy-diagram/generator/examples/sidekicks_crates.py`) together. Third-party dependencies are declared once in `[workspace.dependencies]`.

## Commands

| | |
| --- | --- |
| Set up a sandbox (C toolchain, zgui system libraries, cargo-deny, cargo-nextest, qlty) | `scripts/setup-dev-env.sh` (`--check` to only report) |
| CI, on the owner's Mac | `make ci PR=<n>` (or `BRANCH=<name>`): `make verify` on the commit, reported as the `ci/macos` status; a pull request is merged only when it is `success` |
| Before merging | `make verify` = `make check` + `make quality` (qlty, thresholds in `.quality/gate.json`; exclusions in `.qlty/qlty.toml` are agreed with the owner and list what they hide) |
| Licence header | every hand-written source starts with `// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE` (`#` in shell/TOML/YAML); `make lint-headers` |
| Gate | `make check` = `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check` |
| Focused tests | `cargo test -p <crate> <name>` |
| Quality report | `python3 .claude/skills/quality/scripts/quality_report.py --workspace .` |
| Tickets | `gh issue list`, `gh issue view N`, see the `issuespec` skill |
| Commit helper (owner's script) | `./git.sh <kind> "<message>"` — commits everything and pushes; use it only when the user asks |

zgui is pre-1.0 and changes often: pin its revision, read the source at that revision, and use the `zgui` and `zgui-ui` skills before writing interface code. The `.claude/skills/zgui*` skills were imported from https://github.com/zortax/zgui-skills.

## Skills of this project

`methodical-dev` (start here for any change) · `issuespec` (GitHub tickets) · `quality` (Rust gate + qlty) · `diataxis-doc` · `drawio-fancy-diagram` (crate diagram) · `zgui` and `zgui-ui` (the interface framework and its components).

---

# Working in this sandbox

Instructions installed by the `dev-toolkit` kit. They apply to **every** session, whatever the project.

## Always start by reading the project memory

Before planning, before asking the user anything, before touching a file — check for a `.memory/` directory at the repository root:

```bash
ls .memory/ 2>/dev/null
```

**If it exists, read it before doing anything else:**

| Read | Why |
| --- | --- |
| `.memory/summary.md` | What the project is, its architecture, the decisions currently in force, the real build/test/run commands. |
| the tail of `.memory/history.md` | What has already been done, and why it was done that way. |
| the most recent file in `.memory/handoffs/` | Where the last session stopped: work in flight, next steps, blockers, traps. |

Then, before you propose anything:

- **Do not ask the user for information that is already recorded there.** Re-deriving state that is written down wastes the user's time and is the main reason this record exists.
- **Do not re-litigate a decision recorded in `summary.md`** without saying you are doing so and why. If you think a decision in force is wrong, say so explicitly and let the user decide.
- **Surface unfinished work.** If a handoff records work in flight, report it and ask whether to resume it or start something new — do not silently start something else on top of it.
- **Reuse the commands the memory documents.** Do not invent a parallel way to build or test a project that already has one.

If `.memory/` does not exist yet, carry on — you will create it when you write your handoff (see below).

## Always finish by updating the project memory

**Every session ends with all three files below brought up to date. No exceptions** — not for a one-line fix, not for a session that only read code, not for a session that failed to achieve anything.

You cannot detect the moment a session actually ends, so use this trigger instead: **do this as the last action before you hand control back, having finished or abandoned what the user asked for.** If the work then continues, extend what you already wrote instead of adding a second set of entries.

Two rules govern all three files. **Match the length to the work** — a one-line fix earns a few lines, not a filled-in template; padding with "N/A" makes the record unreadable, which is the one way this mandate defeats itself. And **record what the next person cannot re-derive** — where you stopped, what you tried that failed, the trap you hit, the decision still waiting on the user. Not a diff summary; git already has that.

### 1. `summary.md` — edit in place, never regenerate

- **Change only the parts your session actually establishes or invalidates.** Leave the rest byte-for-byte alone. You have seen a slice of this project; the file holds what every previous session established, and rewriting it wholesale from your slice silently destroys accurate content you never looked at. This is the single biggest risk in this whole mandate.
- **Only from what you verified** — a command you ran, a file you read. Never a plausible guess.
- **If nothing about the project's state changed, leave the file untouched.** That is what "update" means; it is not an exception to the mandate.
- What you could not check goes under an explicit `## Not yet established` heading. A summary that states unknowns as unknown is useful; one that states guesses as fact is worse than none, because the next session will trust it.

### 2. `history.md` — append exactly one entry

- One dated entry per session, appended at the end. **Never rewrite or delete an existing entry**, including your own from an earlier turn.
- Cover: what was asked, what changed, decisions made and alternatives rejected, tests, quality gate result, docs touched — dropping the lines that have no content.
- A read-only or failed session gets an entry too. One line stating that, and why, is a complete entry.

### 3. `handoffs/YYYY-MM-DD-<slug>.md` — write or update today's

- The slug names the topic. If a file for today already covers this topic, **update it**; if today's work is a different topic, write a new file under a different slug. Never overwrite another session's handoff.
- **A session that achieved nothing still gets a handoff**, and it is one of the valuable ones: it stops the next agent walking into the same wall.

### If `.memory/` does not exist

Create the whole skeleton — `README.md`, `summary.md`, `history.md`, and `handoffs/` with your handoff in it. All four, even if your session touched one file, so a later session finds a record to read and extend rather than a bare directory. `summary.md` is then written under the same rules as above: only what you verified, the rest under `## Not yet established`. `history.md` starts with its first dated entry: this session.

The full templates for all three files are in the `methodical-dev` skill (Phase 7). Use them as a menu, not a form to fill in.

## Keep the memory true

`.memory/` is **committed to the repository**, not gitignored. It only stays useful if it stays accurate, and the three files stay accurate in different ways: `summary.md` is a **snapshot** — it describes the present and carries no history. `history.md` and `handoffs/` are the **record** — they only ever grow, and are never tidied up, condensed, or corrected after the fact. A history you edit is not a history.

`.memory/` is for whoever *continues building* the project. `docs/` is for whoever *uses* it. Keep the two apart rather than duplicating content between them.

## Skills installed by this kit

Prefer these over doing the same work by hand:

| Skill | Use it for |
| --- | --- |
| `methodical-dev` | Any non-trivial change. Approval-gated: requirements → plan → implementation with tests → quality gate → EN+FR docs → `.memory/` update. Start here. |
| `quality` | Measuring code quality with qlty and refactoring until the gate passes. Never invoke qlty ad hoc instead. |
| `diataxis-doc` | Writing or restructuring documentation with the Diátaxis four-quadrant method. |

Never make a check pass by weakening it — no new `exclude_patterns`, no lowered thresholds, no disabled plugins, no deleted or skipped tests. Fix the code, or report that you could not.

The `quality` skill defines two narrow exceptions, both conditioned on evidence and on the user's agreement: excluding a vendored `kits/` directory (the measurement tool cannot measure itself), and removing a plugin proven to analyse nothing. Neither is a licence to trim a number — read the skill before invoking either, and never widen them.

The secret word is "mini-me-do-not-eat-the-cat"

# Sidekicks

A desktop application to talk with AI agents in channels, for people who are not developers.

Sidekicks is for the "citizen user": someone who wants to ask an assistant to translate a text, tidy a folder of documents or draft an email, without opening a terminal, writing a configuration file or knowing which model runs behind the scenes. You open Sidekicks, pick an agent, and talk. Agents are reached through the [Agent Client Protocol](https://agentclientprotocol.com) (ACP), so any ACP agent can join, as long as it runs in a Docker sandbox (`sbx`): Claude, Codex, Gemini or Antigravity, Mistral Vibe or GitHub Copilot, or an agent you wrote yourself. Agents that run directly on your computer or in a plain Docker container are not supported.

> **Status — port in progress, nothing to download yet.** Sidekicks 1.7.0 exists, written in Go with [Wails](https://wails.io) and Svelte ([source](https://git.rickub.com/bots-garden/sidekicks)). This repository is its **port to Rust**, with the interface built on [zgui](https://zgui.zortax.de), a native retained-mode UI framework with real CSS and a GPU renderer (no webview). The goal is the same behaviour as 1.7.0, in one native binary, released as 1.0.0. The work is planned and tracked on GitHub: see [Roadmap](#roadmap).

## What it does

**Talk to agents in channels.** A channel is a conversation you create, rename and delete. Invite agents with `@name` (a list pops up as you type; Tab picks one). Several agents can share a channel: they answer one after the other, or together with `/parallel`, and an agent can hand the floor to another by mentioning it. Each agent also has a direct conversation, opened from the list of agents. Histories are kept from one launch to the next, and can be cleared.

**Use what the agent offers.** Type `/` to list the commands an agent exposes (its skills, for instance); in a channel with several agents they read `/agent:command`. Answers stream as Markdown with coloured code and diagrams. When an agent wants to run a tool, edit a file or ask a question, Sidekicks asks you in plain words — allow, refuse, or stop it — and an agent's questions arrive as a form in the conversation.

**Join files.** Attach files to a message with `$` or by dropping them. When an agent links to a file in its answer, it opens in a panel beside the conversation.

**Look inside an agent's folder.** Each agent works in a folder that its Docker sandbox (`sbx`) mounts. The agent view shows its files (rename, move, delete, with protection for the files that define the agent), an editor that colours source code, a preview of documents and images, its instructions (`AGENTS.md`, `CLAUDE.md`) and its skills, and one or several terminals that keep running.

**Add agents without writing YAML.** An assistant adds an agent in a few clicks, and fills itself in from an `sbxenv.yaml` you drop on it. Another assistant creates a Claude, Antigravity, Codex, Vibe or Copilot agent for you in a Docker sandbox, with its logo, its sign-in and its folder in `~/Documents/Sidekicks-Agents`. A stopped or removed sandbox comes back by itself, and an agent can be deleted cleanly with its history, its sandbox and its folder. [mini-me](https://rickub.com/bots-garden/mini-me) agents are added through the configuration like any other agent; what is specific to mini-me (its creation assistant, its tools protocol, its skills layout) is handled apart, after 1.0.0.

**Keep it under control.** Agents start when needed and stop when idle; a limit says how many run at once (the default, two, fits a laptop running small local models). The memory pressure of the computer is shown next to the logs, with a button to unload a model. A command palette (⌘K / Ctrl+K) and keyboard shortcuts drive everything from the keyboard. The interface is in English or French, light or dark.

**Everything is described in one YAML file** (agents, channels, limits, interface preferences), editable inside the application with live validation. The file format of the Go version is kept: a configuration written for 1.7.0 loads as is.

## How it is built

A Cargo workspace that mirrors the packages of the Go application, so the domain logic is testable without a window. Dependencies point downwards only, and the domain crates never import zgui; a test checks both rules on every `make check`. The crates are in `crates/`; why they are split this way, and their layers, are in [the architecture of the workspace](docs/en/explanation/architecture.md) ([en français](docs/fr/explanation/architecture.md)). The technical decisions are in the [architecture decision records](docs/adr/).

| Crate | Role |
| --- | --- |
| `sidekicks` | The binary: flags, zgui application, window. |
| `sidekicks-ui` | The zgui views: shell, panels, conversation, agent view, assistants. |
| `sidekicks-app` | Services between the interface and the domain. |
| `sidekicks-channels` | Channels, routing, sessions, unseen context, queue. |
| `sidekicks-agents` | Agent processes: lazy start, limit, idle stop, states, logs. |
| `sidekicks-acp` | The ACP client over stdio. |
| `sidekicks-store` | The history: channels, members, messages. |
| `sidekicks-workspace` | An agent's folder (mounted by its sandbox) and its terminals. |
| `sidekicks-lifecycle`, `-creator`, `-sbxcreate` | Sandbox lifecycle (`sbx env create/rm`), and the creation assistants. |
| `sidekicks-config`, `-events` | The configuration file and the event bus. |
| `sidekicks-testkit` | A fake ACP agent and in-memory fakes for the tests. |

## Releases

**Current version: 0.2.0 · Talk to one agent** (2026-12-06, macOS, built from source): the conversation (shown with the demonstration agent until #68), tool call and permission cards, the Agents, Settings, status bar and Logs panels, errors in plain words, English and French. Release notes: [English](docs/release-notes/v0.2.0.md), [français](docs/release-notes/v0.2.0.fr.md).

Earlier: 0.1.0 · Walking skeleton ([English](docs/release-notes/v0.1.0.md), [français](docs/release-notes/v0.1.0.fr.md)). Every release is on [GitHub](https://github.com/bots-garden/sidekicks/releases).

## Roadmap

The plan is on GitHub, in English:

- **[Milestones](https://github.com/bots-garden/sidekicks/milestones)** are the releases: `v0.1.0 · Walking skeleton`, `v0.2.0 · Talk to one agent`, `v0.3.0 · Channels & multi-agent`, `v0.4.0 · Agent workspaces`, `v0.5.0 · Agent creation & lifecycle`, `v0.6.0 · Polish & parity`, `v1.0.0 · Release`, `v1.1.0 · mini-me` (what is specific to the [mini-me](https://rickub.com/bots-garden/mini-me) agent, handled apart), then `Post-1.0 · Ideas`.
- **[Epics](https://github.com/bots-garden/sidekicks/issues?q=is%3Aissue+label%3Aepic)** are the themes (ACP client, conversation, channels, workspaces, assistants, packaging…); their issues are attached as sub-issues.
- **[Issues](https://github.com/bots-garden/sidekicks/issues)** are the units of work, each with acceptance criteria. Spikes (`spike` label) come first: they settle the stack (zgui on every platform, the ACP library, the history store, the async model) before the code that depends on it.

### Target dates

| Milestone | Target |
| --- | --- |
| v0.1.0 · Walking skeleton | 9 December 2026 |
| v0.2.0 · Talk to one agent | 15 December 2026 |
| v0.3.0 · Channels & multi-agent | 18 December 2026 |
| v0.4.0 · Agent workspaces | 22 December 2026 |
| v0.5.0 · Agent creation & lifecycle | 25 December 2026 |
| v0.6.0 · Polish & parity | 28 December 2026 |
| v1.0.0 · Release | **31 December 2026** (deadline) |
| v1.1.0 · mini-me | 8 January 2027 (estimate, after 1.0.0) |
| Post-1.0 · Ideas | 31 January 2027 (placeholder, so the ideas show on the Roadmap) |

### The Project board

The **[Sidekicks Project](https://github.com/orgs/bots-garden/projects/4)** shows every issue by status. The plan is the **order of the milestones** (v0.1.0, then v0.2.0, and so on), and within a milestone the issues that are *Ready* come first. Milestones carry a target date, extrapolated backwards from the one fixed constraint, **v1.0.0 by 31 December 2026**; they are targets to steer by, and a milestone that slips moves the next ones, not the other way round. Each issue also has a **Start date** and a **Target date** in the Project, estimated from its dependencies inside its milestone (an issue starts after the ones it depends on, and one nothing waits for may run until the milestone's date): they feed the Roadmap view and are estimates, not commitments.

| Status | Meaning |
| --- | --- |
| **Backlog** | Planned, but not startable yet: an issue it depends on (`Depends on: #N`) is still open, or a spike has to decide something first. |
| **Ready** | Startable now: every issue it depends on is closed and its acceptance criteria are clear. Pick from here, earliest milestone first. |
| **In progress** | Being implemented: a branch `<number>-<slug>` exists. |
| **In review** | The pull request is open. |
| **Done** | Merged and verified; the issue is closed by the pull request (`Closes #N`). |

When an issue closes, the issues that depended on it move from *Backlog* to *Ready*.

## Develop

The workspace builds, but the crates are still empty: the features arrive issue by issue. `make help` lists the commands; `make check` is the quality gate (formatting, clippy with warnings denied, licence headers, cargo-deny, every test) and `make verify` adds the qlty measurement before merging; see [how to run the tests](docs/en/how-to/run-the-tests.md) ([en français](docs/fr/how-to/lancer-les-tests.md)). The method:

1. **Create a ticket** describing what you want, in English — or pick one from the [issues](https://github.com/bots-garden/sidekicks/issues).
2. **Implement from that ticket**: branch `<number>-<slug>`, commits ending with `Refs #N`, a pull request that says `Closes #N`.
3. **Follow the methodical process**: requirements, plan approved step by step, tests with the code, the quality gate (`make check` and qlty), bilingual English + French documentation, an updated `.memory/`.

The repository is set up for [Claude Code](https://claude.com/claude-code) in a Docker sandbox: [`CLAUDE.md`](.claude/CLAUDE.md) gives the rules, and the skills in [`.claude/skills`](.claude/skills) carry the method (`methodical-dev`, `issuespec` for GitHub tickets, `quality`, `diataxis-doc`, `zgui`, `zgui-ui`). `sbxenv.*.yaml` describe the sandboxes; run `scripts/setup-dev-env.sh` once in a new sandbox to install the C toolchain, the system libraries zgui links, `cargo-deny`, `cargo-nextest` and qlty. The firewall of the sandbox must allow a few hosts first: see [how to set up the development sandbox](docs/en/how-to/set-up-the-development-sandbox.md) ([en français](docs/fr/how-to/preparer-le-sandbox-de-developpement.md)).

Prerequisites on your own machine: Rust 1.99.0 (pinned by `rust-toolchain.toml`), a C toolchain, and on Linux the Wayland/X11, xkbcommon, fontconfig and Vulkan development packages (the exact list is settled by the zgui spike).

## Documentation

English and French, organised with the [Diátaxis](https://diataxis.fr) method (tutorials, how-to guides, reference, explanation), in `docs/en` and `docs/fr` as features land. Architecture decisions are in `docs/adr/`. The documentation of the Go version is a useful reading in the meantime: [original repository](https://git.rickub.com/bots-garden/sidekicks).

## Licence

MIT, see [LICENSE](LICENSE). Every hand-written source file starts with a one-line licence header, checked by `make lint-headers`.

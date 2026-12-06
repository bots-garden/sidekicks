# ADR 0003 — ACP client: the `agent-client-protocol` crate

- **Status**: accepted (2026-12-04) — verified against a fake agent, a hand-written agent and, on the owner's Mac (2026-12-04), the four demo agents through `sbx exec -i` / `sbx env exec -i`; a permission request and `session/cancel` on a real agent are not verified (see "Not verified")
- **Date**: 2026-12-04
- **Issue**: [#19 — Spike: choose the ACP client library for Rust](https://github.com/bots-garden/sidekicks/issues/19)
- **Replaces**: `github.com/coder/acp-go-sdk` v0.13.5 of the Go version (its ADR 0001 targets protocol v1)

## Context

Every agent is reached through the Agent Client Protocol: JSON-RPC 2.0 over the agent's stdin and stdout. The Go version wraps an SDK and targets **protocol v1**; the facts it recorded about real agents (unknown `session/update` kinds are ignored, a prompt may end with a JSON-RPC error, `session/cancel` ends a turn with `cancelled`) are the test oracle here. The spike (`spikes/acp-probe`) drives the official Rust crate with a fake agent built on the crate's own agent side, and with a hand-written agent (`tests/odd_agent.py`) for what a foreign implementation can do on the wire. Its tests are in `tests/scenario.rs`, and pass (also in parallel, five runs in a row).

mini-me is handled apart (epic #118): nothing here depends on it, but the extension mechanism has to carry its `org.mini-me/tools` protocol later.

## Decisions

### 1. Use `agent-client-protocol` 5.x, protocol v1, no unstable feature

[`agent-client-protocol`](https://crates.io/crates/agent-client-protocol) (5.6.1, 2026-11-25; it re-exports the generated types of `agent-client-protocol-schema` 1.22.0) is the official Rust SDK. Against what Sidekicks needs:

| Need | In the crate | Verified |
| --- | --- | --- |
| Protocol v1 client | `Client.v1()`; v2 is *Preview*, behind `unstable_protocol_v2`, and must be chosen explicitly (`ProtocolVersion::LATEST` disappears when it is enabled) | yes |
| `initialize`, `session/new`, `session/prompt` | typed requests, `send_request(..).block_task().await` | yes |
| Streaming | `session/update` notifications, delivered in order, before the prompt response resolves | yes |
| Permission request | typed `RequestPermissionRequest`, options carry a `kind` | yes |
| `session/cancel` | typed notification; the turn ends with `StopReason::Cancelled` | yes |
| A prompt ending with a JSON-RPC error | an `Err` value on that request; the connection lives on | yes |
| Elicitation | **typed and stable** in the schema (`CreateElicitationRequest`, form and URL modes, `_`-prefixed custom modes preserved): no extension method needed | yes (form) |
| Extension methods | any struct with `#[derive(JsonRpcRequest)]` and `#[request(method = "_x/y", response = …)]`; notifications through `UntypedMessage` or a derived notification | yes, both directions |
| A request nobody handles | answered automatically with `Method not found` | yes |
| Agent side, for the fake agent | `Agent.v1()` with the same builder | yes |

The Rust crate is therefore adopted, not a hand-written JSON-RPC layer: it covers the whole v1 schema, including parts the Go version had to leave aside (elicitation), it is maintained by the protocol's authors with a release every few days, and the layer we would write would only be a subset of it. The cost is a dependency tree of about 98 crates (no TLS, no HTTP client; permissive licences: MIT, Apache-2.0, Zlib, Unicode, Unlicense; `r-efi` also offers LGPL-2.1-or-later as one of three alternatives and is only used on UEFI targets; `cargo-deny` evaluates SPDX expressions, so it should pass as long as MIT or Apache-2.0 is allowed, to be confirmed with the real `deny.toml`).

Rules that follow:

- **The crate stays confined to `sidekicks-acp`** (library types never leave that crate, see `CLAUDE.md`): no crate type crosses its API. `sidekicks-acp` exposes Sidekicks events and requests of its own; replacing the crate, or adding v2, touches one crate.
- Sidekicks sends `protocolVersion: 1` and uses **no** `unstable_*` feature. v2 is a later, separate change.
- The dependency is `agent-client-protocol = "5"` in the workspace manifest and **`Cargo.lock` is committed**; the crate adopts new schema versions in minor releases, so a bump (`cargo update -p agent-client-protocol`) is its own change with the tests below, as for zgui (ADR 0002).

### 2. Start the agent with the crate's `AcpAgent`

*Revised on 2026-12-04, after the owner limited Sidekicks to agents that run in Docker sandboxes (`sbx`), described by an `sbxenv.yaml` and driven by `sbx env create/run/rm`; the demo agents are in `agents/`. The first version of this decision said the opposite, for a reason that no longer holds.*

`AcpAgent` (feature `process`) starts a command and talks ACP over its stdin and stdout, but it offers **no way to choose the working directory** of the process. The first version of this ADR needed that, because mm reads `AGENTS.md` and `skills/` relative to its working directory and the Go version started local agents in their folder. With sandboxes only, the host-side command is always `sbx exec -i <sandbox> <program> [arguments]` (for example `sbx exec -i claude claude-agent-acp`): the agent runs inside the sandbox, which mounts the agent's folder at the same path, and the folder is named in `session/new`. The working directory of the host process is irrelevant, so `AcpAgent` and `AcpAgentConfig` (command, arguments, environment) are enough, and `sidekicks-acp` does not write a process layer of its own.

*Revised again on 2026-12-04, after the owner asked to drive the agents through `sbx env`, which Docker documents as experimental.* The host-side command is now `sbx env exec -i <folder> -- <program> [arguments]` rather than `sbx exec -i <sandbox> <program>`: the sandbox is found from the `sbxenv.yaml` of `<folder>` (a path on the command line, so the working directory of the host process is still irrelevant and `AcpAgent` still does), and the application never needs the sandbox's name. `sbx env create --force <folder>` and `sbx env rm --force <folder>` build and remove it; `--no-input` makes `sbx` fail instead of asking. Docker does not document that `sbx env exec -i` hands the agent's stdout through unmodified, which the JSON-RPC stream needs; the run of mini-me below shows it does (`sbx env exec -i -w <folder> <folder> -- mm --acp`), and the owner reported the other demo agents working the same way. The first reference run of Claude went through `sbx exec -i claude …`.

What `AcpAgent` brings: the child starts in its own process group and is stopped with `SIGTERM` to the group then `SIGKILL` after a grace period (so a wrapper such as `sbx exec` does not leave orphans); a non-zero exit is reported with the tail of stderr; `with_debug` hands every line, stderr included, to a callback, which feeds the per-agent logs of #45. The probe's `run()` uses it with the fake agent and the hand-written agent.

**Verified with a real agent (2026-12-04, the owner's Mac, `agents/claude`, `sbx exec -i claude claude-agent-acp`).** `initialize`, `session/new` and a prompt run through `AcpAgent` over `sbx exec -i`; the agent identifies itself as `@agentclientprotocol/claude-agent-acp`, answers protocol version **1**, streams three chunks (`Hello! How` / ` can` / ` I help you today?`) and stops with `EndTurn`. **All four demo agents, 2026-12-04, through `sbx env exec -i <folder> -- <program>`** (the owner reported Claude, Antigravity and Codex as working with the commands of the test guide of 18:20, without pasting their reports; the report of mini-me was pasted: agent name `developer`, protocol version 1, chunks `Hello` and `!`, `EndTurn`). The programs: `claude-agent-acp`, `agy acp`, `codex-acp`, `mm --acp`.

Two more facts, from mini-me:

- **`mm` must start in its workspace to find `.mm/agent.yaml`**: `-w <folder>` on `sbx env exec` did it (`-config <file>` is the other way and was not needed). The command the application builds for an agent therefore carries the workspace; it is part of the agent's configuration.
- **A refused network connection can come back as a misleading agent error.** The sandbox firewall denies the host service the agent uses (`localhost:9931`, the model server of the host) and `mm` reported `llamacpp: authentication failed … is $LLAMA_API_KEY set and valid?` while no key was involved; `sbx policy log <sandbox>` showed the denial. `sidekicks-agents` has to show agent errors verbatim but should point at the network policy when the agent's error mentions a connection or authentication and the log shows a denied host (#45, #43 and the error states).
Two facts for the code that builds the session:

- **The `cwd` of `session/new` must be a folder that exists inside the sandbox.** The agent checks it on its side and answers a typed error (`Invalid params: cwd does not exist on the machine running the agent`) otherwise: the probe's own working directory was refused, and so was a path through `..` (it goes through folders the sandbox does not mount). The agent's workspace as an absolute, normalised path was accepted, so on this Mac the sandbox sees the mounted folder at the same path as the host. `sidekicks-workspace` (#87) and `sidekicks-acp` pass that path and never a relative or `..` path.
- The error came back as an ordinary JSON-RPC error on one request and the connection was intact: the "an error is a normal outcome" rule holds with a real agent.

Two limits to design around, both for the issues that follow:

- Ending the `sbx exec` client does not necessarily end the program it started inside the sandbox (the Go version found the same with `docker exec`, ADR 0007). The stop sequence of #39 closes stdin first, and the sandbox lifecycle (#86) is where a stuck agent is dealt with.
- `AcpAgent` is not the only way in: `ByteStreams` over streams from a process Sidekicks starts itself works too (a test of the probe does it, in a chosen directory, with `async-process`). It stays available if a host working directory or another launch mode is ever needed.

### 3. Behaviours to rely on, and to design around

- **A v1 client refuses an agent that answers another version**, with an error that names it (`unsupported ACP protocol version 0 …`, `required ACP protocol version 1 but peer negotiated 2 …`); tested with answers 0, 2 and 3 from a hand-written agent. Sidekicks turns it into a plain message ("this agent speaks a version of ACP this application does not support"). The fake agent built on the crate's agent side cannot be used for this check: that side normalises the version it answers.
- **An unknown `session/update` kind is dropped, not fatal**: `SessionUpdate` has no catch-all variant, so the typed handler is not called for it, and the connection and the following updates are unaffected (tested). The cost is that such an update is invisible, even to logs. If the logs need it, a raw dispatch handler has to be added (not verified).
- **Handlers must not wait for the user.** A handler that returns at once, with the `Responder` moved to a task (`cx.spawn`) that answers later, keeps the connection dispatching: `session/cancel` got through while a permission request was still open, and the turn ended before the dialog was answered (tested with a 300 ms delay). A handler that awaited the user would block every other message of that connection. The permission dialogs, elicitation forms and the "client tools" all follow this pattern.
- **Order is preserved**: updates that the agent sent before answering the prompt are all delivered before the prompt resolves (the streamed text, an elicitation and a permission in the middle of a turn arrive in order).
- **The crate does not depend on a runtime**: it uses `futures` and `async-io`, and `tokio` is only one of its development dependencies. The tests ran under `tokio` (current-thread). The choice of the runtime for the application is spike #21.

### 4. The probe is the seed of the test kit

`spikes/acp-probe/src/bin/fake_agent.rs` (prompts: a normal turn with chunks, an unknown update, an elicitation, a permission, a client extension call and an unhandled method; `boom` ends with an error; `hang` waits for a cancel; `permwait` waits on a permission or a cancel; `cwd` reports its working directory) and `tests/scenario.rs` are the model of the fake ACP agent of `sidekicks-testkit` (issue #28). The hand-written agent (`tests/odd_agent.py`) stays the way to check a wire behaviour the crate's agent side would hide.

## Not verified

- **The four demo agents were run on macOS; the other agents named in #19 (`vibe-acp`, `copilot --acp --stdio`) were not**, they are not in `agents/`. `sbx` is not installed in the development sandbox, so everything real goes through the owner's Mac. Only the reports of Claude (`sbx exec -i`) and mini-me were pasted. Also not run on a real agent: a **permission request** (a prompt that makes the agent write a file shows it in the report), **`session/cancel`**, an agent that answers another protocol version, and whether the `sbx exec` process and the program inside end when the client ends.
- Windows: the probe was built and tested on Linux and macOS (the three tests pass on both). The crate has Windows-specific code (it hides the console window of the child) that was not exercised; Windows is verified after 1.0.0 (#121).
- Client capabilities (`fs/*`, `terminal/*`), `session/load`, modes and config options, and the client capability that tells an agent that elicitation is supported: typed in the crate, not exercised.
- Protocol v2 (Preview), and the rendering of very long streamed messages.
- A raw handler for unknown updates (decision 3).

## Consequences

- `sidekicks-acp` depends on `agent-client-protocol = "5"` (no feature) and exposes its own types; `Cargo.lock` is committed; a bump is a deliberate change.
- `sidekicks-acp` starts the agent with `AcpAgent` from a command that `sidekicks-agents` and `sidekicks-workspace` build (`sbx exec -i <sandbox> <program>`); `ByteStreams` stays the escape hatch.
- Elicitation uses the standard schema types; the extension mechanism is kept for `_trust/decision` and, later, `org.mini-me/tools` (epic #118).
- Every handler that needs the user answers from a spawned task.
- `spikes/acp-probe` stays as the seed of #28 and #39 (its fake agent and scenario move into `sidekicks-testkit`, #28) and is deleted by the last of them. A permission request and `session/cancel` against a real agent are checked in #39.

## Verified with `sidekicks-acp` on the Mac (2026-12-06, #39)

The production client (not the probe) against two demo agents through `sbx env exec -i -w <workspace> <folder> -- <program>`: claude-agent-acp 0.115.0 and mm v2.2.1 — handshake, a streamed turn with a tool call, `session/cancel` mid-answer (`Cancelled`), and, with mm in `yolo: false`, a cancel sent while a permission request was still open: the turn ended `Cancelled` before the late answer to the permission. The demo agents are configured not to ask permissions (Claude `bypassPermissions`, mm `yolo: true`); the interface still has to handle the requests of agents that ask.

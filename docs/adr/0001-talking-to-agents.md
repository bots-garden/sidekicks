# ADR 0001 — Talking to agents with ACP

- **Status**: accepted (2026-12-05) — port of the Go version's [ADR 0001](https://git.rickub.com/bots-garden/sidekicks/src/branch/main/docs/adr/0001-acp.md), whose decisions stand; the library choice is [ADR 0003](0003-acp-client-library.md)
- **Issue**: [#24](https://github.com/bots-garden/sidekicks/issues/24)

## Context

Sidekicks is agent-agnostic: every agent is reached through the [Agent Client Protocol](https://agentclientprotocol.com) (ACP), JSON-RPC 2.0 over the agent's standard input and output. The Go version settled what Sidekicks uses of the protocol after tracing real agents. The Rust port keeps those decisions; what changed is the library (ADR 0003) and where agents run: only in `sbx` sandboxes, started with `sbx env exec -i <folder> -- <program>` (CLAUDE.md rule 9).

## Decisions

### 1. Protocol version 1

Sidekicks sends `protocolVersion: 1` and refuses, with a message a person can act on, an agent that answers another version (`AgentError::UnsupportedProtocol`, #39). Version 2 is an idea after 1.0 (#106).

### 2. One ACP session per (channel, agent)

ACP is one client and one agent. A channel can hold several agents, so each member of a channel gets its own session (`session/new` with the agent's folder as `cwd`, a folder the sandbox mounts). One agent process serves all its sessions; routing between the agents of a channel is Sidekicks' job ([ADR 0009](0009-channels.md)).

### 3. What is used

| Direction | Method / update | Used for |
| --- | --- | --- |
| client → agent | `initialize` | version, capabilities, `agentInfo` |
| client → agent | `session/new` | one per (channel, agent) |
| client → agent | `session/prompt` | a turn; the answer carries `stopReason` |
| client → agent | `session/cancel` | the Stop button; the turn ends with `cancelled` |
| client → agent | `session/load` | only for an agent that announces `loadSession` |
| agent → client | `agent_message_chunk`, `agent_thought_chunk` | the streamed answer, the folded reasoning |
| agent → client | `tool_call`, `tool_call_update` | tool cards |
| agent → client | `session/request_permission` | the permission card |
| agent → client | `usage_update` | the context gauge |
| agent → client | `available_commands_update` | the `/` popup |
| agent → client | `plan` | the plan |
| agent → client | elicitation | forms (#43) |

Unknown `session/update` kinds are ignored, never errors: agents add new ones over time. The client capabilities `fs/*` and `terminal/*` are not advertised.

### 4. Facts that shape the interface

Kept from the Go traces, still true for the demo agents: no agent of `agents/` announces `loadSession` except where noted in ADR 0009; slash commands arrive in an `available_commands_update` right after `session/new`; permission options carry a `kind` (`allow_once`, `allow_always`, `reject_once`, `reject_always`), and the interface chooses by kind, never by position; a turn may end with a JSON-RPC error instead of a stop reason, which is a normal outcome to show; a small model can loop on a refused tool call, so "Reject" maps to "never in this session" when offered and the card offers to stop the turn; standard error is captured per agent and shown in its log, never mixed with the answer.

## Consequences

- `sidekicks-acp` is the only crate that names the library; it exposes Sidekicks' own types (#39).
- A permission handler never waits inside the connection: it returns a future the person answers later, so `session/cancel` always gets through (verified with the fake agent of `sidekicks-testkit`).

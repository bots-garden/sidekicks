# ADR 0007 — Architecture: crates, data model and events

- **Status**: accepted (2026-12-05) — port of the Go version's [ADR 0003](https://git.rickub.com/bots-garden/sidekicks/src/branch/main/docs/adr/0003-architecture.md) to a Cargo workspace; implemented by #23 and #25
- **Issue**: [#24](https://github.com/bots-garden/sidekicks/issues/24)

## Context

The Go version is one module with packages under `internal/`, a Wails bridge and a Svelte interface. The port is one native Rust application with a zgui interface ([ADR 0002](0002-ui-stack.md)). The domain logic must stay testable without a window: the development sandbox cannot open one.

## Decisions

### 1. A workspace of crates that mirrors the Go packages

Fourteen crates in `crates/`, in seven layers; a crate depends only on crates of a lower layer, and only `sidekicks-ui` and the `sidekicks` binary may reach zgui. The edges between domain crates are the imports of the Go packages. The table, the reasons and the rejected alternatives are in [the architecture explanation](../en/explanation/architecture.md); the diagram is `docs/diagrams/crates.drawio` (generated, see that page). The `layering` test of `sidekicks-testkit` enforces the rules on the real dependency graph.

### 2. The diagram is part of the definition of done

Any change that adds, removes or re-wires a crate updates, in the same change, `LAYERS` of the layering test, the architecture page (EN and FR) and the diagram.

### 3. Configuration and stored state are separate

The configuration file (agents, channels, limits, interface) belongs to the person and keeps the Go format unchanged ([ADR 0004](0004-configuration-yaml.md)); Sidekicks rewrites it only through lossless edits. What Sidekicks learns while running (messages, memberships, session ids, last commands of each agent) lives in the store ([ADR 0005](0005-history-store.md)), one database per configuration file.

### 4. Data model

A **channel** has an id, a name, an optional description, and is either a named channel or the direct conversation of one agent. A **membership** links an agent to a channel and keeps its ACP session id and the last message it has seen. A **message** has an id that sorts by time, a channel, a role (user, agent, system), an author agent, parts (text, thought, tool call, plan), whether it is done or queued, a stop reason or an error, attachments by reference, and a creation time ([ADR 0008](0008-conversations.md)).

### 5. Events from the domain to the interface

The domain reports through `Emitter<E>` of `sidekicks-events` (#25): a typed event per Go event name, an unbounded channel drained once per wake by the interface, adjacent events merged. The catalogue and the merging rules are in `docs/en/reference/events.md`. The domain never holds a handle on the interface.

### 6. One runtime, owned by the binary

tokio is created by the binary and given to zgui; domain crates may use its timers and channels, the ACP client and the store stay runtime-agnostic ([ADR 0006](0006-async-runtime.md)).

## Consequences

- New crates (for example for preferences or local-model memory pressure, Go packages `prefs`, `memory`) are added by the issue that needs them, with the three updates of decision 2.

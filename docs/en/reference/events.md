# Reference: the events

Everything the domain reports to the interface goes through the event bus of `sidekicks-events`. The API (traits, types, examples) is documented in the code: `cargo doc -p sidekicks-events --open`. This page lists the catalogue and the merging rules.

## The bus

| Piece | Role |
| --- | --- |
| `Emitter<E>` | The trait the domain crates depend on: `emit(event)`, never blocks, never fails. Any `Fn(E)` closure is one. |
| `channel::<E>()` | Creates the bus: a `ChannelEmitter<E>` (cloned into the domain) and an `EventReceiver<E>` (the interface's end). Unbounded. |
| `EventReceiver::next_batch()` | Waits for one event, then takes everything queued and merges adjacent events; `None` once every emitter is gone. |
| `EventReceiver::try_batch()` | The same without waiting; empty when nothing is queued. |
| `EventReceiver::backlog()` | How many events wait; near zero while the interface keeps up. |
| `Coalesce` / `coalesce` | Which adjacent events merge into one. |
| `Named` / `EventName` | The catalogue name of an event (`agent:state`…). |
| `Recorder<E>` | An emitter that keeps every event, for tests (`all`, `named`, `take`). |
| `Mapped` | Converts a crate's event into the application's event type. |
| `Discard` | Drops every event. |

An event emitted after the receiver is gone is dropped silently; `ChannelEmitter::is_closed()` tells the domain so.

## On the interface side

`sidekicks_ui::bridge::drain_events(receiver, apply)` runs a UI-thread task, owned by the view it is called in, that loops on `next_batch()` and gives each batch to `apply`, which writes the signals in one go. Unmounting the view ends the task and drops the receiver. The interface reaches the bus through `sidekicks_app::events` (a re-export), never through `sidekicks-events` directly.

## The catalogue

The names are those of the Go application.

| Name | Payload | Defined in | Merges with the next event when |
| --- | --- | --- | --- |
| `config:changed` | path, valid, problems | `sidekicks-events` (`ConfigChanged`) | always: the last reload wins |
| `agent:state` | agent, status (stopped, starting, ready, busy, error), error | `sidekicks-events` (`AgentState`) | same agent: the last state wins |
| `agent:log` | agent, line | `sidekicks-events` (`AgentLog`) | never |
| `agent:progress` | agent, step (checking, preparing, connecting), line, since | `sidekicks-events` (`AgentProgress`) | same agent: the last step wins |
| `workspace:changed` | agent | `sidekicks-events` (`WorkspaceChanged`) | same agent |
| `terminal:output` | terminal, data | `sidekicks-events` (`TerminalOutput`) | same terminal: data appended |
| `terminal:exit` | terminal | `sidekicks-events` (`TerminalExit`) | never |
| `channels:changed`, `turn:changed` | the channel list; a channel's turn | `sidekicks-channels` (issue #68) | — |
| `message:updated`, `message:delta`, `usage:changed` | a message; a change of a streaming message; context use | issue #40 | deltas of the same message part (planned) |
| `permission:requested`, `permission:resolved` | a permission request; its id | issue #41 | never (planned) |
| `form:requested`, `form:resolved` | a form; its id | issue #43 | never (planned) |
| `commands:changed` | an agent's slash commands | issue #42 | — |

Only adjacent events merge, so the order of everything else is kept.

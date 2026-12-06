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
| `config:changed` | path, valid, problems, agents, channels, agents to restart | `sidekicks-events` (`ConfigChanged`) | always: the last reload wins, the agents to restart of both are kept |
| `agent:state` | agent, status (stopped, starting, ready, busy, error), error | `sidekicks-events` (`AgentState`) | same agent: the last state wins |
| `agent:log` | agent, line | `sidekicks-events` (`AgentLog`) | never |
| `agent:progress` | agent, step (checking, preparing, connecting), line, since | `sidekicks-events` (`AgentProgress`) | same agent: the last step wins |
| `workspace:changed` | agent | `sidekicks-events` (`WorkspaceChanged`) | same agent |
| `terminal:output` | terminal, data | `sidekicks-events` (`TerminalOutput`) | same terminal: data appended |
| `terminal:exit` | terminal | `sidekicks-events` (`TerminalExit`) | never |
| `channels:changed` | the channel list | `sidekicks-channels` (issue #68) | — |
| `turn:changed` | channel, busy, the agent answering, how many messages of the person wait | `sidekicks-channels` (`ChannelEvent::TurnChanged`, `TurnChanged`) | same channel: the last state wins |
| `message:updated` | the whole message: id, channel, agent, role (user, agent, system), parts, done, queued, stop reason (on a message of the person, `Cancelled` = never sent), error | `sidekicks-channels` (`ChannelEvent::MessageUpdated`, `Message`) | same message: the last version wins |
| `message:delta` | channel, message id, part index, part kind (text, thought, tool, plan), change: text appended or whole part replaced | `sidekicks-channels` (`ChannelEvent::MessageDelta`, `MessageDelta`) | same part of the same message: appended text is appended, a replaced part wins (text appended after it is added to it) |
| `usage:changed` | channel, agent, usage (tokens used, window size; 0 when unknown) | `sidekicks-channels` (`ChannelEvent::UsageChanged`, `UsageChanged`) | same agent in the same channel: the last usage wins; the conversation's context gauge follows it ([the conversation](the-conversation.md)) |
| `permission:requested` | the request: id (`p-1`…), channel, agent, message it goes under, tool call (id, title, kind, raw input and the input as a person reads it, locations), options in the order to show them, refusals already given in the turn | `sidekicks-channels` (`ChannelEvent::PermissionRequested`, `Permission`) | never |
| `permission:resolved` | id, channel, agent, outcome (the option chosen and its kind, or cancelled), refusals in the turn | `sidekicks-channels` (`ChannelEvent::PermissionResolved`, `PermissionResolved`) | never |
| `form:requested`, `form:resolved` | a form; its id | issue #43 | never (planned) |
| `commands:changed` | an agent's slash commands | issue #42 | — |

Only adjacent events merge, so the order of everything else is kept: a `message:delta` never merges into a `message:updated` of the same message, so a finished message never overtakes its last fragments.

## Messages and their deltas

The message events are built from what an agent streams. `sidekicks-acp` passes each `session/update` on as an `Update` (a message or thought fragment, a tool call and its updates with their kind, status, input, output, locations and diffs, the plan, the usage, the slash commands); `Message::apply(&update)` adds it to the message being answered and returns the `MessageDelta` to emit:

| Update | Effect on the message | Change in the delta |
| --- | --- | --- |
| message or thought fragment | appended to the last part when it is of the same kind, else a new part | the fragment (`Append`) |
| tool call | a new tool part | the whole part (`Replace`) |
| tool call update | the tool part of that call changes in place, only in the fields the update gives; a content it gives replaces the output and the diffs (a new part when the call was never announced) | the whole part (`Replace`) |
| plan | replaces the plan part (a new part the first time) | the whole part (`Replace`) |
| usage, commands | none: they are `usage:changed` and `commands:changed` | no delta |

The interface keeps its copy of the message up to date with `Message::apply_delta`; applying the merged deltas gives the same message as applying each of them.

## Permission requests

`Permissions` (in `sidekicks-channels`) holds the permission requests waiting for the person. The session handler of a channel passes each `session/request_permission` of its agent to `Permissions::request`, which emits `permission:requested` and gives back the future the connection waits on.

| Call | Effect | Event |
| --- | --- | --- |
| `request(channel, agent, answer, request)` | records the request (`p-1`, `p-2`…), sorts its options, completes its title and kind from the answer being written when the agent only named the tool call | `permission:requested` |
| `answer(id, option)` | gives the person's choice to the agent; refused when the request no longer waits (`NotPending`) or does not offer the option (`UnknownOption`); a refusal (`reject_once` or `reject_always`) counts for that agent in that turn | `permission:resolved` (the option and its kind) |
| `cancel(channel, agent)` | Stop: answers "cancelled" every request of the channel (of one agent when given) | `permission:resolved` (cancelled), once per request |
| `begin_turn(channel, agent)` | the refusal count of the agent starts from zero | none |
| `pending(channel)` | the requests still waiting, for a view opened late | none |

Rules:

- **The options are chosen by kind, never by position.** They are shown allow once, allow always, then "never" (`reject_always`) **before** "reject once" (`reject_once`); a plain "Reject" chooses "never" when the agent offers it (`Permission::reject_option`).
- **A request is answered once.** A second answer, or an answer after Stop, is refused. When the connection stops waiting (the agent's turn was cancelled), the request is resolved "cancelled".
- **Stop always ends the turn.** `Connection::cancel` (in `sidekicks-acp`) sends `session/cancel` and answers the session's open requests "cancelled" itself, as ACP requires, so an agent that waits for that answer ends its turn.
- **After `PROPOSE_STOP_AFTER` (2) refusals in a turn**, the next request of that agent has `propose_stop()` set: the card offers to stop the agent, because a small model refused once asks again and again.

# ADR 0008 — Conversations: sessions, turns, messages and permissions

- **Status**: accepted (2026-12-05) — port of the Go version's [ADR 0004](https://git.rickub.com/bots-garden/sidekicks/src/branch/main/docs/adr/0004-conversations.md); decision 1 of that ADR (conversations in memory) was replaced in Go by channels ([ADR 0009](0009-channels.md)) and is not ported
- **Issue**: [#24](https://github.com/bots-garden/sidekicks/issues/24)

## Decisions

### 1. A direct conversation is a channel with one member

Clicking an agent opens its direct conversation, which is the channel flagged `direct` with that agent ([ADR 0009](0009-channels.md)). Everything below applies to every channel.

### 2. Sessions follow the agent process

A session is opened (`session/new`, cwd = the agent's folder) the first time a channel needs the agent, and kept while the same process runs. When the process changed (idle stop, room made for another agent, crash), the next message opens a new session that receives the recent messages of the channel (ADR 0009, decision 4).

### 3. One turn at a time, a queue for the rest

A message sent while an agent answers is queued (`queued`) and sent when the turn ends. Stop sends `session/cancel`, answers the pending permission requests "cancelled" as ACP requires, and drops the queue; the dropped messages are marked not sent.

### 4. Messages are made of parts

| Part | Content | While streaming |
| --- | --- | --- |
| text | Markdown | fragments appended |
| thought | the agent's reasoning, folded | fragments appended |
| tool | a tool call (title, kind, status, input, output, diffs) | the whole part replaced |
| plan | plan entries | replaced |

A finished agent message carries its stop reason or its error. System messages carry a code the interface turns into a sentence in its language: the domain produces no sentence for people.

### 5. Events, merged per frame

`message:updated`, `message:delta`, `turn:changed`, `permission:requested|resolved`, `usage:changed` are defined by the channel crates with their types and merged through `Coalesce` ([ADR 0007](0007-architecture.md), #25): a finished message never overtakes its last fragments because only adjacent events merge.

### 6. Permissions in plain words, with a way out

The card says what the agent wants in plain words, shows the command or the file, flags commands that may destroy data (`rm`, `mv`, `dd`, `git reset`, an overwriting `>`), offers the agent's options under Sidekicks' own labels chosen by kind, maps "Reject" to "never in this session" when offered, and offers to stop the turn after repeated refusals ([ADR 0001](0001-talking-to-agents.md), fact list).

### 7. Readable agent errors

A turn that ends with a JSON-RPC error shows the agent's own explanation (`AgentError::Agent`), with a hint at the sandbox's network policy when the text suggests a blocked service (#39).

### 8. Stopping an agent: stdin, then SIGTERM, then SIGKILL

The agent's standard input is closed, then its process group gets SIGTERM, then SIGKILL two seconds later. This is the ACP library's own sequence (`AcpAgent`), tested against an agent that ignores both (#39). Ending the `sbx env exec` client may not end the program inside the sandbox: the sandbox lifecycle handles that (#86).

### 9. Settings: the domain validates, the editor displays

The Settings view edits the file in a code editor; live validation runs the loader of `sidekicks-config` (schema, cross-entry rules, messages with lines in the interface language); saving refuses an invalid text and writes a valid one ([ADR 0004](0004-configuration-yaml.md)).

### 10. Opening another file

Opening another configuration forgets the channels' runtime state, stops every agent, loads the file with its problems, watches it, and records it in the preferences (last opened, 8 recent) (#34).

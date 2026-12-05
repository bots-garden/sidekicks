# ADR 0009 — Channels and multi-agent conversations

- **Status**: accepted (2026-12-05) — port of the Go version's [ADR 0006](https://git.rickub.com/bots-garden/sidekicks/src/branch/main/docs/adr/0006-channels.md); the store engine changes ([ADR 0005](0005-history-store.md))
- **Issue**: [#24](https://github.com/bots-garden/sidekicks/issues/24)

## Decisions

### 1. Channels and direct conversations are one thing

A direct conversation is a channel with one member and no name, flagged `direct` with the agent's name; it opens from the Agents panel, which shows its unread answers. The same code streams, queues and stores both.

### 2. Who answers

1. `/agent:command arguments` goes to that agent, sent as `/command arguments`.
2. Otherwise the agents mentioned with `@name` answer, one after the other, in the order of the mentions; a mentioned agent that is not a member is invited first, and the channel says so.
3. Otherwise the last agent who spoke answers; with a single member, that member.
4. Otherwise nobody, and the channel says to mention an agent.

Answering in parallel was rejected: two local models generating at once on a laptop are both slower, and the second answer could not take the first into account. An agent answers one channel at a time; a message for an agent busy elsewhere waits.

### 3. What each agent reads

Each member has its own session for the channel and remembers the last channel message it has seen. Before its turn, it receives the finished messages it has not seen (at most the last 20, each cut at 1 500 characters), then the user's text, introduced so that the agent answers directly instead of imitating the transcript. A slash command is sent alone.

### 4. After a restart

The session id is stored with the membership. An agent that announces `loadSession` gets `session/load` (its replayed history is ignored: the interface shows the store's); otherwise a fresh session's first prompt carries the last messages of the channel, its own answers included. The person sees no difference.

### 5. The store

redb ([ADR 0005](0005-history-store.md)), one database per configuration file under `<user config dir>/sidekicks/data/<hash of the path>/`, keys `channel/`, `member/`, `msg/<channel>/<ulid>`, `direct/<agent>` and `value/<key>` (for example the last commands of each agent, so that `/` can suggest them before the agent starts). Histories of the Go version are not imported (#67, decided 2026-12-04).

### 6. The interface

Events are keyed by channel; `channels:changed` carries the whole list and `commands:changed` an agent's commands. The composer opens a popup after `@` (agents, filtered on name and title) and after `/` at the start of a message (the members' commands, `/agent:command` when several members offer one).

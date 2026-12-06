# Reference: agent states and transitions

Sidekicks starts an agent the first time it is needed, keeps a limited number running, and stops the ones left idle. This page lists the states an agent can be in, what moves it from one to another, and the events the interface receives. The code is in the `sidekicks-agents` crate (`Manager`).

Only agents in Docker sandboxes are started (`runtime: type: sbx` in [the configuration file](configuration.md)). The agent is started with its `command` and `args` exactly as the file writes them, for example `sbx env exec -i -w <workspace> <folder> -- claude-agent-acp`. Its `PATH` is the one of the person's login shell, followed by Sidekicks' own and the usual install folders of `sbx` (`/opt/homebrew/bin`, `/usr/local/bin`, `~/.local/bin`…), so `sbx` is found even when Sidekicks is opened from the Finder; an `env` that sets `PATH` keeps its own.

## States

| State | Meaning |
| --- | --- |
| `stopped` | No process. The initial state of every supported agent. |
| `starting` | The process is launched and the ACP handshake (`initialize`) is in progress. |
| `ready` | Running and idle. |
| `busy` | Running and used by at least one conversation. |
| `error` | The start failed, the process exited on its own, or the agent's runtime is not supported. The state carries the reason. |

## Transitions

| From | Event | To |
| --- | --- | --- |
| `stopped`, `error` | start requested (first use, or the start button) | `starting` |
| `starting` | handshake succeeds | `ready`, or `busy` when the start was for a conversation |
| `starting` | handshake fails, protocol other than ACP version 1, no answer within 30 seconds | `error` |
| `ready` | used by a conversation | `busy` |
| `busy` | the last conversation using it is done | `ready` |
| `ready`, `busy` | stop requested, Sidekicks quits | `stopped` |
| `ready` | unused for `limits.stopIdleAgentsAfter` (checked every 30 seconds; `0` never stops it) | `stopped` |
| `ready` | another agent must start, the limit is reached, and this one is the least recently used idle agent | `stopped` |
| `ready`, `busy` | the process exits on its own or is killed from outside (noticed at once, without talking to the agent), or a conversation finds the agent stopped | `error`, with the exit status and the last lines of the standard error; `afterStop` runs (never restarted automatically) |
| `starting` | stop requested | `stopped` once the start ends |
| any | another configuration file is opened (Open…, Recent…) | `stopped` (busy ones included); then the agents of the new file, all `stopped` |
| any | the agent is removed from the configuration | `stopped`, then it is no longer listed |

An agent in the `error` state is started again the next time it is needed, except an agent whose runtime is not supported (below).

## The limit of running agents

At most `limits.maxRunningAgents` agents run at once (`starting`, `ready` and `busy` count). When another agent must start at the limit, the least recently used `ready` agent is stopped to make room. When every running agent is `busy`, nothing is stopped and the start is refused with:

```text
too many agents running: 2 agent(s) busy (claude, codex), the limit is 2
```

## Unsupported runtimes

An agent whose `runtime.type` is `local` (also what an agent without `runtime` gets) or `container` is listed, is in the `error` state from the start, and is never started. Its message is in the interface language (`ui.language`):

| Language | Message |
| --- | --- |
| English | This agent uses the runtime "local", which Sidekicks does not run: only agents in Docker sandboxes are supported (runtime: type: sbx). Its entry is kept in the configuration as written. |
| French | Cet agent utilise le runtime « local », que Sidekicks ne lance pas : seuls les agents dans des sandboxes Docker sont pris en charge (runtime: type: sbx). Son entrée est gardée telle quelle dans la configuration. |

## Stopping an agent

Stopping an agent closes its connection: its standard input is closed, then its process group gets `SIGTERM`, then `SIGKILL`. An agent still running 5 seconds after the stop began is killed, and its log says so.

Each time an agent's process ends — stopped, evicted, crashed, or because Sidekicks quits — its `afterStop` command, when it has one, runs in the agent's `workspace`, with the agent's `env` added to Sidekicks' environment. What it prints goes to the agent's log, prefixed with `afterStop: `, followed by its exit status when it is not 0. It is stopped after 30 seconds.

## Quitting

When Sidekicks quits:

1. no agent is given to a conversation any more;
2. every turn in progress is cancelled (`session/cancel`), and conversations have 5 seconds to end them;
3. every agent is stopped at the same time; one still running after 5 seconds is killed;
4. once its own process has ended, each agent's `afterStop` runs (30 seconds at most), at the same time as the others'.

So quitting takes at most 5 + 5 + 30 seconds, whatever the agents do. Sidekicks quits this way when its window is closed.

## When the configuration changes

When the file is saved (in Sidekicks or another editor) and is valid, the agents follow it at once: an agent added is listed `stopped`, an agent removed is stopped (its `afterStop` runs) and no longer listed, and the new limits (`maxRunningAgents`, `stopIdleAgentsAfter`) apply. An agent that is running keeps the definition it was started with; its new definition is used at its next start. Such an agent is named in the `restartToApply` of `config:changed`, and the Agents panel says "restart to apply changes" ([the Agents panel](agents-panel.md)).

## Logs

The lines an agent writes on its standard error, and the lines of its `afterStop`, are kept per agent: the last 200. They are sent to the interface as `agent:log` events **only while a panel shows that agent's log**; the panel receives the kept lines when it opens.

## Events

| Event | Sent when |
| --- | --- |
| `agent:state` | An agent changes state; carries the error message in the `error` state. |
| `agent:progress` | A starting agent connects (step `connecting`) or writes a line while starting. |
| `agent:log` | An agent (or its `afterStop`) writes a line, while its log is shown. |

The payloads and how they merge are in [the events reference](events.md).

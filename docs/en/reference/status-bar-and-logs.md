# Reference: the status bar and the Logs panel

The status bar, at the bottom of the window, says how many agents run; the Logs panel, in the dock, shows what an agent writes on its standard error. Both follow the agents live, through the `agent:state` and `agent:log` events ([the events](events.md), [agent states](agent-states.md)). The code is in `sidekicks-ui` (`sidekicks_ui::agents`) and `sidekicks-app` (`sidekicks_app::agents`).

## The status bar

The status line has up to three parts, separated by `·`:

| Part | Shown | Example (English) | Example (French) |
| --- | --- | --- | --- |
| The running agents: `starting`, `ready` or `busy` | always | `● 2 active agents`, `● 1 active agent` | `● 2 agents actifs`, `● 1 agent actif` |
| The agents in the `error` state | when there is at least one | `1 in error` | `1 en erreur` |
| The configuration file | when one is loaded | `Configuration: config.yaml` | `Configuration : config.yaml` |

It changes as soon as an agent changes state, when another configuration file is opened (`config:changed`), and with the language of the interface. It is announced as a status to screen readers.

## The Logs panel

| Part | What it does |
| --- | --- |
| A button per agent (by title) | Chooses whose log is shown. The first agent of the configuration is shown at first; the chosen button is marked as on. |
| The log | The last 200 lines the agent wrote on its standard error, oldest first, with the lines of its `afterStop` (prefixed `afterStop: `). While it is empty: "Nothing yet: the log fills up when the agent starts." |

The panel shows the lines Sidekicks kept when it opens, then each new line as the agent writes it. Sidekicks sends the new lines to the interface **only while the panel is shown**: choosing another panel or folding the dock stops them, and the lines written meanwhile are kept (the last 200) and shown at the next opening. Choosing another agent moves the watch to that agent's log.

Without any agent, the panel says "No agent yet."

## For developers

| Item | Where | Role |
| --- | --- | --- |
| `AgentService` | `sidekicks_app::agents` | What the interface asks: the agents (`agents()`) and a log to watch (`watch_log()`, which gives the kept lines and a watch that stops the new ones when dropped). |
| `ManagerAgents` | `sidekicks_app::agents` | The service of the application, over the agent manager and the configuration's titles and icons. |
| `Agents` | `sidekicks_ui::agents` | The agents' list and the log shown, as signals; provided once above the shell (`Agents::new(service).provide()`), fed by the bus (`drain_events(receiver, move \|batch\| agents.apply(&batch))`). |
| `status_line` | `sidekicks_ui::agents` | The status line, for `Shell(status = Signal::derive(status_line(move \|\| settings.file())))`; the file name is read from a closure, so it follows a signal. |
| `Settings::file()` | `sidekicks_ui::settings` | The file name of the configuration in use, a signal kept up to date by `Settings::apply` (`config:changed`). |
| `LogsPanel` | `sidekicks_ui::agents` | The Logs panel of the dock. |

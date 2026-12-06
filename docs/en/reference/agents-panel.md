# Reference: the Agents panel

The Agents panel, in the dock, lists the agents of the configuration with their avatar, their state and their actions. There is no separate list of direct messages: a direct conversation with an agent opens from this panel. The code is in `sidekicks-ui` (`sidekicks_ui::agents::AgentsPanel`).

## The list

The button at the top, `▾ Agents (3)`, folds the list (`▸`) and unfolds it; screen readers hear "Fold or unfold the list of agents" and whether it is expanded. The agents come in the order of the configuration. Without any agent, the panel says "No agent yet."

Each agent has a row:

| Part | What it shows or does |
| --- | --- |
| The dot | The state at a glance: grey when stopped, green when ready, amber when starting or busy, red in error. Decorative. |
| The avatar and the title | Clicking them opens the agent's direct conversation (screen readers: "Open the conversation with Claude"). The row of the conversation shown is highlighted. |
| The state | `stopped`, `starting…`, `ready`, `busy` or `error`; while the agent starts, the step it is at: `getting ready…` (its sandbox is looked at), `creating its sandbox…`, then `starting…`. A running agent whose definition changed in the configuration adds `· restart to apply changes` (French: `· à redémarrer pour appliquer les changements`) until it is restarted or stopped. |
| 📂 | Opens the agent's view: its folder and its terminals ("Open the folder of Claude"). |
| ▶ | Starts the agent, when it is stopped or in error ("Start Claude"). |
| ↻ and ■ | Restart or stop the agent, when it is starting, ready or busy ("Restart Claude", "Stop Claude"). |
| The error | Under the row, in the error state: why the agent failed or is not supported, and what to do, the technical text folded ([error messages](error-messages.md)). |

The states and what moves an agent from one to another are in [agent states](agent-states.md).

The list follows the configuration: each `config:changed` ([the events](events.md)) reloads it, so an agent added to the file appears (stopped), an agent removed disappears, and a new title or icon shows at once.

## Avatars

| The agent's `icon` | The avatar |
| --- | --- |
| `logo:<name>`, a logo Sidekicks ships (`claude`, `gemini`, `antigravity`, `openai`, `mistral`, `copilot`) | The brand's logo on a disc, drawn in the text colour of the theme |
| An emoji (`🤖`, `☕`, a flag…) | The emoji as it is |
| A letter or a word | Its first letter, uppercased and without its accent, in a coloured circle |
| Nothing, or an unknown logo | The first letter of the title (then of the name), in a coloured circle |

The colour of a circle comes from the agent's name, so it stays the same from one launch to the next; there are five colours (`--zui-color-chart-1` to `-5` of the theme, each readable under the circle's letter in the light and the dark scheme).

## For developers

| Item | Where | Role |
| --- | --- | --- |
| `AgentService::start`, `stop`, `restart` | `sidekicks_app::agents` | Run in the background; how it goes arrives as `agent:state` (a failed start puts the agent in the error state). |
| `Agents::direct()` | `sidekicks_ui::agents` | The agent whose direct conversation was asked for (a signal, set by `open_direct`). The conversation view reads it, and calls `close_direct()` when it shows something else. |
| `Agents::agent_view()` | `sidekicks_ui::agents` | The agent whose view was asked for (📂), for the agent view to read and clear (`close_agent_view()`). |
| `Avatar::of(icon, title, name)` | `sidekicks_ui::agents` | Which avatar an agent gets. |
| `Agents::is_outdated(name)` | `sidekicks_ui::agents` | Whether the agent is marked "restart to apply changes": set by the `restartToApply` of `config:changed`, cleared by its next `starting`, `stopped` or `error` state. |

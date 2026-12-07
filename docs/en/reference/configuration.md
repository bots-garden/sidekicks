# Reference: the configuration file

- **Format version**: 1, unchanged from the Go version of Sidekicks: a configuration written for it loads as is.
- **Schema**: [`crates/sidekicks-config/schema/config.schema.json`](../../../crates/sidekicks-config/schema/config.schema.json) (JSON Schema 2020-12), the contract shared with the Go version.
- **Code**: the `sidekicks-config` crate (`cargo doc -p sidekicks-config --open` for the API).

One YAML file describes the agents Sidekicks can talk to, the channels created at startup, and a few preferences. Conversations, messages and ACP sessions are not in it.

## Location

The file is looked up in this order; the first one that applies wins (an empty value counts as absent):

| # | Source | Example |
| --- | --- | --- |
| 1 | the `--config <path>` command-line flag | `sidekicks --config ~/agents/team.yaml` |
| 2 | the `SIDEKICKS_CONFIG` environment variable | `SIDEKICKS_CONFIG=~/agents/team.yaml` |
| 3 | the last file opened from the application, kept in the preferences ([below](#preferences)) | — |
| 4 | the default location: `<user config dir>/sidekicks/config.yaml` | macOS: `~/Library/Application Support/sidekicks/config.yaml`; Linux: `$XDG_CONFIG_HOME/sidekicks/config.yaml`, or `~/.config/sidekicks/config.yaml`; Windows: `%AppData%\sidekicks\config.yaml` |

In the first three, `~` is your home folder and a relative path is relative to the folder the command was typed in.

When the default file does not exist, Sidekicks creates it, with comments in English explaining each key, no agent, and a `general` channel. An existing file is never touched.

### Preferences

Sidekicks keeps its own preferences, apart from the configuration, in `<user config dir>/sidekicks/preferences.json`, next to the default file: the configuration file opened last from the application and the recent ones (8 at most, the most recent first, without repetition). The file is the one of the Go version, so both versions share it. A missing or damaged file is the same as empty preferences.

```json
{
  "lastOpened": "/Users/me/team/config.yaml",
  "recent": [
    "/Users/me/team/config.yaml",
    "/Users/me/Library/Application Support/sidekicks/config.yaml"
  ]
}
```

## Keys

Unknown keys are **errors**, at every level: a misspelt `comand:` is reported, never silently ignored.

### Top level

| Key | Type | Required | Default | Meaning |
| --- | --- | --- | --- | --- |
| `version` | integer | yes | — | Format version; only `1` exists. |
| `ui` | object | no | | Interface preferences. |
| `limits` | object | no | | Resource limits. |
| `agentTools` | object | no | | The tools Sidekicks offers the agents that can discover them ([below](#agenttools)). |
| `agentsFolder` | path | no | `~/Documents/Sidekicks-Agents` | Where the assistants that create agents make one folder per agent: absolute, `~/…`, or relative to this file. |
| `agents` | list of agents | yes | | The agents available with `@name`. May be empty (`agents: []`). |
| `channels` | list of channels | no | `[]` | Channels created at startup when they do not exist yet. |

### `ui`

| Key | Values | Default | Meaning |
| --- | --- | --- | --- |
| `theme` | `system`, `light`, `dark` | `system` | Colour theme; `system` follows the operating system. |
| `language` | `en`, `fr` | `en` | Language of the interface: its labels and the messages about this file. |

### `limits`

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `maxRunningAgents` | integer ≥ 1 | `2` | How many agents may run at the same time. |
| `stopIdleAgentsAfter` | duration ([below](#durations)) | `10m` | Stops an agent unused for this long. `0` never stops it. |
| `maxAgentHandoffs` | integer, 0 to 10 | `3` | In a channel, how many times one message may be handed from agent to agent: an agent whose answer mentions another member with `@name` gives it the floor. `0` turns it off. |

### `agentTools`

The tools Sidekicks offers the agents that can discover them (today, mini-me agents). Sidekicks reads these keys so that a file written for the Go version loads; the tools themselves come with a later version, and until then the keys have no effect.

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `enabled` | boolean | `true` | `false`: no tool is offered. |
| `offer` | list of tool names | all | Only these tools are offered; an empty list offers none. The names: `memory_pressure`, `about_sidekicks`, `current_channel`, `list_channels`, `list_agents`, `search_messages`. |

### An agent

| Key | Type | Required | Default | Meaning |
| --- | --- | --- | --- | --- |
| `name` | identifier | yes | | Lowercase letters, digits, `-`, `_`; starts with a letter; 32 characters at most. Used as `@name` and `/name:command`. **Unique.** |
| `title` | text | no | `name` | Name shown in the interface. |
| `icon` | text, 16 characters at most | no | | An emoji, a letter, or `logo:<name>` for a logo Sidekicks ships (`claude`, `gemini`, `antigravity`, `openai`, `mistral`, `copilot`). Without it, the first letter of `title` is shown in a circle. |
| `description` | text | no | | One sentence shown in the `@` list. |
| `command` | text | yes | | The program serving ACP on stdio: a bare name is looked up in `PATH`, a path is relative to this file. For an agent in an sbx sandbox, `sbx`. |
| `args` | list of text | no | `[]` | Its arguments, passed as they are. |
| `env` | map text → text | no | | Extra environment variables. |
| `afterStop` | list of text, at least one | no | | Command run each time the agent's process ends: the program (resolved like `command`), then its arguments. |
| `workspace` | path | no | the folder of this file | The agent's folder on this computer, the one its sandbox mounts. |
| `protect` | list of text | no | | Files of the agent's folder the interface may neither change nor delete: paths relative to the folder, or patterns (`*` and `?` within a name, `**` for any number of folders). |
| `runtime` | object | no | `{type: local}` | Where the agent runs ([below](#runtime)). |

### `runtime`

| `type` | Extra keys | Supported |
| --- | --- | --- |
| `sbx` | `sandbox` (required), `workspacePath`, `lifecycle` | **yes**: the agent runs in a Docker sandbox (`sbx`). |
| `local` | none | **no** |
| `container` | `container` (required), `workspacePath`, `lifecycle` | **no** |

`workspacePath` is the absolute path of the workspace inside the sandbox; it defaults to `workspace` (sbx mounts the folder at the same path).

**Only agents in an sbx sandbox are supported.** An agent whose `type` is `local` — which is also what an agent without `runtime` gets — or `container` still loads: it is listed, shown in the error state with a message saying why, and never started. Its entry is **never removed or rewritten** when Sidekicks saves the file, so a configuration shared with the Go version keeps working there.

### `runtime.lifecycle`

Optional commands that manage the agent's sandbox. Each command is a list: the program (a bare name is looked up in `PATH`, a path is relative to this file), then its arguments.

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `folder` | path | `workspace` | Folder the commands run in. |
| `create` | list of text, at least one | | Creates the sandbox when it does not exist. |
| `stop` | list of text, at least one | | Stops it. |
| `remove` | list of text, at least one | | Removes it. |

```yaml
runtime:
  type: sbx
  sandbox: milo-sbx
  lifecycle:
    folder: /Users/me/agents/milo   # where sbxenv.yaml is
    create: [sbx, env, create, --force]
    stop: [sbx, stop, milo-sbx]
    remove: [sbx, env, rm, --force]
```

### A channel

| Key | Type | Required | Meaning |
| --- | --- | --- | --- |
| `name` | text, 1–64 characters | yes | Shown as `#name`. **Unique.** May contain accents and spaces. |
| `description` | text | no | Shown when hovering the channel's name. |
| `agents` | list of agent names | no | Members invited when the channel is created. Each must be the `name` of an agent. No duplicates. |

## Durations

`stopIdleAgentsAfter` takes a duration written as in the Go version: a number followed by a unit, `ms`, `s`, `m` or `h`, possibly several in a row, and the number may have a decimal part. `0`, as a number or as text, means "never".

| Written | Means |
| --- | --- |
| `30s` | 30 seconds |
| `10m` | 10 minutes |
| `1h30m` | 1 hour 30 minutes |
| `1.5h` | 1 hour 30 minutes |
| `250ms` | a quarter of a second |
| `0` or `"0"` | never |

A space, a unit spelt out (`10 minutes`), a number without unit other than `0`, or a negative number is an error.

## Paths

- A relative path is resolved **against the folder of the configuration file**, never against the current directory: a folder holding a configuration and its agents can be moved as a whole.
- `~` at the start of a path (`~` alone or `~/…`) is your home folder.
- `command` and the first word of `afterStop` and of the `lifecycle` commands: a bare name (`sbx`, `mm`) is looked up in `PATH` when the agent starts; anything containing `/` or starting with `~` is a path, resolved as above.
- `args` are passed as they are, without rewriting.

## Validation

Sidekicks checks the file in this order, and reports every problem of the first check that fails:

1. **YAML syntax**: the file must be YAML whose top level is a mapping.
2. **The schema**: the keys, types, values and required keys above (`config.schema.json`, the same as the Go version).
3. **The rules the schema cannot express**: agent names are unique; channel names are unique; every name in a channel's `agents` is the name of an agent.

A file with errors is not used: the previous configuration stays in use, and the file is never written by Sidekicks in that state.

**Warnings** do not prevent using the file; the rest works:

| Warning | When |
| --- | --- |
| Unsupported runtime | An agent whose `runtime.type` is `local` or `container`, or that has no `runtime`. It is shown in the error state and never started; its entry is kept as written. The other agents keep working. |
| Command not found | The `command` (or the first word of `afterStop`) of a supported agent is neither a file (for a path) nor an executable in `PATH` (for a bare name). It may be installed later. |
| Unknown tool | A name of `agentTools.offer` is not one of the tools; the other names still work. |
| Unknown logo | An `icon: logo:<name>` names a logo Sidekicks does not ship; the agent shows a letter. |

### Messages

Every problem names its line and its key, in the language of `ui.language` (English by default), and says how to fix it. An unknown key is reported on the key itself, with the closest known key when it is at most two letters away.

| Problem | Message (English) | Message (French) |
| --- | --- | --- |
| `name: Alice Smith` | line 3 — agents[0].name: "Alice Smith" is not a valid name: lowercase letters, digits, "-" or "_", no space, starting with a letter (e.g. "alice") | ligne 3 — agents[0].name : « Alice Smith » n'est pas un nom valide : minuscules, chiffres, « - » ou « _ », sans espace, en commençant par une lettre (ex. « alice ») |
| `comand: mm` | line 4 — agents[0].comand: unknown key "comand"; did you mean "command"? | ligne 4 — agents[0].comand : clé inconnue « comand » ; vouliez-vous dire « command » ? |
| `command` missing | line 3 — agents[0]: the key "command" is missing | ligne 3 — agents[0] : il manque la clé « command » |
| `stopIdleAgentsAfter: 5` | line 3 — limits.stopIdleAgentsAfter: "5" is not a valid duration (e.g. 30s, 10m, 1h30m, or 0) | ligne 3 — limits.stopIdleAgentsAfter : « 5 » n'est pas une durée valide (ex. 30s, 10m, 1h30m, ou 0) |
| `sandbox:` with `type: local` | line 7 — agents[0].runtime.sandbox: the key "sandbox" makes no sense with this runtime type | ligne 7 — agents[0].runtime.sandbox : la clé « sandbox » n'a pas de sens avec ce type de runtime |
| two agents called `a` | line 5 — agents[1].name: there is already an agent called "a"; names must be unique | ligne 5 — agents[1].name : il y a déjà un agent nommé « a » ; les noms doivent être uniques |
| `agents: [bob]` in a channel, no agent `bob` | line 5 — channels[0].agents[0]: no agent is called "bob" | ligne 5 — channels[0].agents[0] : aucun agent ne s'appelle « bob » |
| `type: container` (warning) | line 8 — agents[1].runtime.type: the agent "box" runs with the runtime "container", which Sidekicks does not support: only agents in an sbx sandbox can start (runtime: type: sbx). Its entry is kept as written. | ligne 8 — agents[1].runtime.type : l'agent « box » utilise le runtime « container », que Sidekicks ne prend pas en charge : seuls les agents dans une sandbox sbx peuvent démarrer (runtime: type: sbx). Son entrée est gardée telle quelle. |

A YAML syntax error is reported in English when the file cannot be read far enough to find its `ui.language`.

## Saving

Sidekicks saves the text of the file as it is, after checking it with every rule above: a file with errors is never written, and the previous one is kept. The file is replaced in one step, so a program reading it never sees half of it. Comments, quotes, the order of the keys and the entries of unsupported agents stay exactly as written.

## Adding and removing an agent

The assistants that create an agent add its entry at the end of `agents`, and removing an agent takes its entry out, together with its name in the `agents` of every channel. Both edit the text in place: every other line of the file stays exactly as written, comments, quotes, emoji and the entries of unsupported agents included. An empty `agents: []` becomes a list of entries; a file without `agents` gets one. The result is checked like a save, so an agent whose name is already taken is refused and nothing is written.

One difference with the Go version: the comment written just above a removed entry stays in the file.

## Reloading

Sidekicks watches the file and reloads it about 0.2 seconds after each save, by Sidekicks or by another editor (a save in several steps counts once). A valid file is taken into account at once; a file with errors leaves the previous configuration in use, and its problems are shown. An agent that is running keeps the definition it was started with: when a save changes it, or changes the tools offered to the agents (`agentTools`), the agent is marked "restart to apply changes" in the Agents panel until it is restarted. Agents added or removed, and the new limits, are taken into account at once ([agent states](agent-states.md)).

## Full example

```yaml
version: 1

ui:
  theme: system
  language: en

limits:
  maxRunningAgents: 2
  stopIdleAgentsAfter: 10m

agents:
  - name: claude
    title: Claude
    icon: logo:claude
    description: Writes texts and code
    command: sbx
    args: [env, exec, -i, /Users/me/agents/claude, --, claude-agent-acp]
    workspace: /Users/me/agents/claude
    runtime:
      type: sbx
      sandbox: claude
      lifecycle:
        create: [sbx, env, create, --force]
        remove: [sbx, env, rm, --force]

  # Written for the Go version: loads, shown in the error state, kept as it is.
  - name: alice
    command: mm
    args: ["-acp", "-config", "agent.yaml"]
    workspace: ./agents/alice

channels:
  - name: general
    agents: [claude]
```

## Where programs are looked for

An application opened from the Finder or a desktop launcher does not inherit the PATH of your shell. At start, Sidekicks asks your login shell (`$SHELL -i -l`, or `/bin/zsh` on macOS and `/bin/sh` elsewhere when `SHELL` is not set) for its PATH, waiting at most 3 seconds, and looks for programs (`sbx`, an agent's `command`, `afterStop`) in, in this order: that PATH, the PATH Sidekicks inherited, then `/opt/homebrew/bin`, `/usr/local/bin`, `~/.local/bin`, `~/.docker/bin`, `~/bin`. A shell that takes longer, or prints nothing, is ignored. On Windows the inherited PATH is used as it is.

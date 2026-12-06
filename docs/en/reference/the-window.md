# Reference: the window

The window is built by the `Shell` of `sidekicks-ui` (`cargo doc -p sidekicks-ui --open`).

## Layout

| Part | Where | What it does |
| --- | --- | --- |
| Dock bar | left edge | one button per panel (shows it and unfolds the dock), then the fold button (`«` / `»`) |
| Dock panel | after the dock bar | the panel chosen; its width is dragged with the divider or the arrow keys on it (Home / End: narrowest / widest; Enter: fold) |
| Centre | the rest | the conversation or the agent view (a welcome text for now) |
| Status bar | bottom | how many agents run and how many are in error, the configuration in use ([details](status-bar-and-logs.md)) |

The dock takes 24 % of the window at first, between 12 % and 50 %.

## Panels

| Id | Title | Icon | Holds (issue) |
| --- | --- | --- | --- |
| `channels` | Channels | `#` | the channels (#69) |
| `agents` | Agents | `◎` | the agents and their state ([details](agents-panel.md)) |
| `settings` | Settings | `⚙` | the configuration editor; never shown at launch |
| `logs` | Logs | `≡` | the agents' standard error ([details](status-bar-and-logs.md)) |

## The saved layout

`layout.json`, in the folder of the default configuration file (`~/Library/Application Support/sidekicks/` on macOS, `$XDG_CONFIG_HOME/sidekicks/` or `~/.config/sidekicks/` on Linux). It is written on every change and read at launch; a missing or damaged file gives the default layout.

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `dock` | number | `24` | the dock's share of the window, in %, kept between 12 and 50 |
| `collapsed` | boolean | `false` | whether the dock is folded |
| `panel` | text | `"channels"` | the panel shown; an id no longer registered shows the first panel; `"settings"` is read as the default panel at launch |

## macOS

The window has no title bar: the content runs under the window buttons, and the dock, the panel and the centre leave 28 px at their top for them.

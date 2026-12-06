# How to edit or switch the configuration from Sidekicks

This guide shows how to change the configuration file from the **Settings** panel, and how to open another configuration file. It assumes you know the [configuration format](../reference/configuration.md).

## Edit the current file

1. Click **Settings** (⚙) in the dock. The panel shows the path of the file and its text, coloured as YAML. Sidekicks always starts with another panel open: Settings is shown only when you ask for it.
2. Type your change. The text is checked as you type, with the same rules as when the file is loaded: under the editor, each problem is listed with its line and its key, in the language of the interface; a mark in the margin shows the line. "No problem: the configuration is valid." means the text can be saved.
3. Click **Save**. The button stays disabled while the text has an error (warnings, such as an unsupported runtime, do not prevent saving) or while it is the same as the file. The text is written exactly as typed, comments included, and taken into account at once. If the file cannot be written, the panel says why and what to do ([error messages](../reference/error-messages.md)).
4. **Revert** puts the text of the file, as it is on disk, back in the editor.

## Open another configuration file

1. In **Settings**, type the path of a `.yaml` file in the field at the bottom and click **Open…**.
2. Sidekicks loads that file, even if it has problems, which are then shown; the file is watched in place of the previous one. A path that is not a file is refused with a message saying what to do ([error messages](../reference/error-messages.md)), and the file in use stays.
3. The file is remembered: **Recent files** lists the last ones opened (8 at most), each a button that opens it again, and the next launch opens the last one (unless `--config` or `SIDEKICKS_CONFIG` says otherwise).

## Variants

- **You prefer your own editor**: edit the file anywhere; Sidekicks reloads it on every save. The Settings panel shows the new text the next time it is opened, or when you click **Revert**.
- **Go back to the default file**: open `~/Library/Application Support/sidekicks/config.yaml` (macOS) or `~/.config/sidekicks/config.yaml` (Linux).
- **Forget the recent files**: delete `preferences.json` next to the default configuration.

## Not there yet

- A file dialog to choose the file (the path is typed for now).
- Stopping the agents and switching the channels' history when another file is opened: they arrive with the agent manager and the history store.
- Suggesting keys as you type.

## See also

- Every key of the file, reloading, adding an agent → [Reference: the configuration file](../reference/configuration.md)
- Why the domain validates and the editor only displays → [ADR 0008](../../adr/0008-conversations.md), decision 9

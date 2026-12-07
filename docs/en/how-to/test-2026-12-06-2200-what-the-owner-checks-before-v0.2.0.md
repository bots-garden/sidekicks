# What the owner checks before v0.2.0 (test guide, 2026-12-06)

Everything of v0.2.0 that the sandbox cannot check, because it needs a real window, VoiceOver or real sbx agents, in one page and in the order to do it. It applies to `main` after the merge of #170; it is not edited afterwards. Report what fails with the number of the part (for example "3.2 fails: …"); a part that works needs no report. Once parts 1 to 6 are done, the release 0.2.0 (#110) can be published.

## 0. Before you start (on the Mac)

```bash
git pull
scripts/setup-dev-env.sh --check      # then scripts/setup-dev-env.sh if something is missing
make check                            # should end without error
```

Parts 1 to 4 use the demonstration agent, which needs no sandbox:

```bash
SIDEKICKS_DEMO=1 cargo run -p sidekicks
```

Do them once in the light appearance and once in the dark one (System Settings → Appearance, then relaunch).

## 1. The conversation (#57, #58, #59, #62)

1. Type a long message of several lines: the composer grows with the text up to about a third of the window, then scrolls. Enter sends, Shift+Enter adds a line.
2. The answer streams without flicker: headings, lists, bold, quotes and tables appear as they arrive.
3. A web link in the answer opens in the default browser when clicked or with Enter (links to files do nothing yet: #81).
4. The code blocks are coloured (Rust, TOML, YAML…) and readable in both appearances.
5. At the right of the turn line, the gauge reads "context: 9 % (18k / 200k)" after the first answer and grows with each one.

## 2. Tool calls and permissions (#60, #61)

1. Each answer first shows a "notes.md" card with its diff: removed lines tinted red, added lines green, the rest neutral.
2. A permission card appears (orange border): one plain sentence, `cargo test --workspace`, four buttons with "Allow once" filled, and a quiet "■ Stop demo" on the right.
3. "Allow once": the card says "Allowed once." and the tests run; their card starts folded (40 lines). Click its header, then use Enter and Space on it: it unfolds and folds.
4. Send another message and choose "Refuse just this once": "Refused this time.", the test card fails (red border) and the answer begins with "I did not run the tests, as you asked."
5. Send another message and choose "Always allow in this session": the next message does not ask.
6. Relaunch, send a message and press Stop while the permission card is open: the card says "Not answered: the answer was stopped." and the answer ends.
7. Send a message containing `loop`: failed tool cards pile up, then the stuck banner says "demo is going in circles: 3 tools failed in a row." with a "■ Stop demo" button. Stop ends the answer.
8. Narrow the window: the buttons of the permission card wrap, a long card title is cut on one line.

## 3. Panels and errors (#50, #51, #52, #36)

Launch without the demonstration, with your usual configuration: `cargo run -p sidekicks`.

1. The Agents panel lists the agents of the configuration with their state. Add an agent with `runtime: local` to a copy of the configuration and open that copy (Settings → Open…): its row shows a plain message and what to do, in red; "Technical details" folds and unfolds with the mouse, Enter and Space.
2. Settings → Open… a path that does not exist: the error is explained with what to do.
3. The status bar shows the file name and the agents' counts; the Logs panel shows an agent's log.
4. Set `ui.language: fr` in the configuration, relaunch: every text of the window is in French.

## 4. VoiceOver (#57, #60, #61, #52)

Turn VoiceOver on (Cmd+F5) with the demonstration agent.

1. Tab reaches the composer, the Send/Stop button, each tool card header and each permission button; each is read with its name.
2. A permission card is announced when it appears ("Permission request: demo wants to run a command"); its outcome is read once answered.
3. A tool card header is read with its state ("Command: Run the tests — done, collapsed").
4. An error in the Agents panel is announced as "Error: …".

## 5. Real agents (#170, #46, #159, #35)

With the sandboxes of the demo agents created (`sbx env create --force agents/claude`, and the same for the others you use) and the agents declared in your configuration:

1. Build the application and launch it **from the Finder** (not from a terminal), for example `cargo build -p sidekicks` then double-click `target/debug/sidekicks` in the Finder: ▶ on an agent starts it, which shows `sbx` was found through the login `PATH`.
2. While an agent is ready, change its `args` in `config.yaml` with another editor and save: its row shows "· restart to apply changes"; ↻ clears it.
3. With Settings open and nothing typed, edit `config.yaml` outside: the panel shows the new text at once. Type something without saving, edit the file outside again: your text stays.
4. Add an agent in the file: it appears stopped. Remove a running one: it stops and its `afterStop` runs (its log says so).
5. Kill a running agent from a terminal (`pkill -f claude-agent-acp`): its row turns to `error` at once with the exit status, and it is not restarted.
6. With agents running, open another file (Open… or Recent): they stop, and the panel and the status bar show the new file.
7. Close the window with agents running, then do it again with Cmd+Q: within about 40 seconds the application exits and `ps aux | grep "sbx env exec"` shows nothing left.

Real agents do not answer in a conversation yet: that comes with the channels (#68, v0.3.0).

## 6. The CI and the release

1. `make ci PR=<n>` was run for every pull request of v0.2.0 (done during the work).
2. Report "v0.2.0 checked" (or what failed): the tag `v0.2.0` and the GitHub release are then created from the release notes.

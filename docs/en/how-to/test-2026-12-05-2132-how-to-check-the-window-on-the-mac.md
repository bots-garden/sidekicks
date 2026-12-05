# How to check the window on the Mac (test guide, 2026-12-05)

For the owner, on the Mac: what the headless tests of #48 and #49 cannot see. It applies to `main` after the merge of #49 and is not edited afterwards.

1. `cargo run -p sidekicks`. A window "Sidekicks" opens: the dock bar at the left (`#`, `◎`, `⚙`, `≡`, and `«` at the bottom), the Channels panel, the welcome text in the centre, the status bar at the bottom.
2. **Title bar**: there is none; the three window buttons sit over the top left, and nothing (dock buttons, panel title) is hidden under them.
3. **Colours**: with macOS in light mode the window is light, in dark mode dark (read at launch: change the appearance and relaunch). Text is readable everywhere, the divider between panels is visible.
4. **Resize**: drag the divider between the panel and the centre; it stops at about 12 % and 50 % of the window. Click the divider and use the arrow keys, Home, End, Enter (folds).
5. **Panels and fold**: each dock button shows its panel; `«` folds the dock (the centre takes the room), `»` unfolds it.
6. **Saved layout**: choose Logs, make the dock wider, quit (⌘Q), relaunch: Logs is shown at the same width. The file is `~/Library/Application Support/sidekicks/layout.json`.

Report on #49: a screenshot in each appearance, and anything that differs from the steps above.

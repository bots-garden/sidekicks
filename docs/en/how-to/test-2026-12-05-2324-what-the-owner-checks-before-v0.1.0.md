# What the owner checks before v0.1.0 (test guide, 2026-12-05)

> **Superseded in part** (2026-12-06): the real-agent commands are in [the guide of 2026-12-06](./test-2026-12-06-0048-how-to-recheck-the-acp-client-with-real-agents.md) — `mm` has no `-w` option, and Claude never asks a permission.

Everything the sandbox cannot check, in one place, in the order to do it. It applies to `main` after the merge of #116; it is not edited afterwards. Each part says what to report and where. Once parts 1 to 3 are reported, the release 0.1.0 (#109) can be published.

## 0. Before you start (on the Mac)

```bash
git pull
scripts/setup-dev-env.sh --check      # then scripts/setup-dev-env.sh if something is missing
make check                            # should end without error
```

The demo agents' sandboxes exist: `sbx env create --force agents/claude`, and the same for `agents/mini-me` (for mini-me, also `sbx policy allow network --sandbox developer-sbx localhost:9931`).

## 1. The ACP client with real agents (#39)

```bash
cargo run -p sidekicks-acp --example acp_check -- agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- agents/mini-me mm --acp -w "$PWD/agents/mini-me"
cargo run -p sidekicks-acp --example acp_check -- --cancel agents/claude claude-agent-acp
```

- First two: an `agent:` line with the agent's name, the answer streaming, a `[permission]` line when it asks to run `ls`, then `[turn ended] Ok(EndTurn)` and `[closed] Ok(())`.
- With `--cancel`, in this order: `[permission] …`, `[cancel] sending session/cancel…`, `[turn ended] Ok(Cancelled)`, and only then `[permission] answered late…`.
- An agent that runs `ls` without asking: set `PROMPT` to something that needs a permission (for example, writing a file), or say so.

**Report on #39**: the `agent:` and `[turn ended]` lines of each run, and any error or `[stderr]` text.

## 2. The window (#48, #49)

```bash
cargo run -p sidekicks
```

1. A "Sidekicks" window: dock bar at the left (`#`, `◎`, `⚙`, `≡`, `«` at the bottom), the Channels panel, a welcome text in the centre, a status bar at the bottom.
2. No title bar; the three window buttons over the top left hide nothing.
3. macOS in light mode → light window; dark mode → dark window (read at launch: change and relaunch). Text readable everywhere.
4. Drag the divider: it stops near 12 % and 50 %. Click it and try the arrow keys, Home, End, Enter (folds).
5. Each dock button shows its panel; `«` folds the dock, `»` unfolds it.
6. Choose Logs, widen the dock, quit (⌘Q), relaunch: Logs at the same width (`~/Library/Application Support/sidekicks/layout.json`).

**Report on #49**: a screenshot in each appearance, and anything that differs.

## 3. The development kit (#116)

```bash
docker login
scripts/publish-dev-kit.sh            # builds amd64 and arm64, pushes docker.io/k33g/sidekicks-dev-kit:0.1.0
```

Then add `docker.io/k33g/sidekicks-dev-kit:0.1.0` after the Rust kit in the `kits:` of `sbxenv.opus.yaml` and `sbxenv.sonnet.yaml` (they are read-only inside the sandbox, so only you can), create a **new** sandbox from one of them, and in it:

```bash
scripts/setup-dev-env.sh --check      # expected: "everything is in place", without installing anything
make check
```

**Report on #116**: the output of `--check`, and whether `make check` passed.

## Then

Tell me the three reports are on GitHub: I write the release notes (EN + FR), set the version 0.1.0, tag `v0.1.0`, create the GitHub release (without packages) and close the milestone.

# How to check the ACP client with real agents (test guide, 2026-12-05 2036)

> **Superseded in part** (2026-12-06): the real-agent commands are in [the guide of 2026-12-06](./test-2026-12-06-0048-how-to-recheck-the-acp-client-with-real-agents.md) — `mm` has no `-w` option, and Claude never asks a permission.

This guide is for the owner, on the Mac, with the demo agents of `agents/`. It checks the two criteria of issue #39 that the fake agent cannot: the handshake with a real agent (`mm` among them), and a permission request answered late while `session/cancel` ends the turn. It applies to commit `main` after the merge of #39; it is not edited afterwards.

## Before you start

- The sandboxes exist: `sbx env create --force agents/<name>` for each agent you check.
- For mini-me, the firewall rule of its model server: `sbx policy allow network --sandbox developer-sbx localhost:9931`.

## 1. Handshake and one turn

```bash
cargo run -p sidekicks-acp --example acp_check -- agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- agents/mini-me mm --acp -w "$PWD/agents/mini-me"
```

You should see `agent: AgentInfo { name: …, version: …, … }`, the answer streaming, a `[permission]` line when the agent asks to run `ls` (it is allowed), then `[turn ended] Ok(EndTurn)` and `[closed] Ok(())`.

## 2. Cancel while a permission is open

```bash
cargo run -p sidekicks-acp --example acp_check -- --cancel agents/claude claude-agent-acp
```

Expected order: `[permission] …`, `[cancel] sending session/cancel while the permission is open`, `[turn ended] Ok(Cancelled)`, and only then `[permission] answered late (the turn should be over)`. A `[turn ended]` line that comes after `answered late` means the cancel did not get through: report it on #39.

## What to report on #39

For each agent: the `agent:` line, the `[turn ended]` line of each run, and any `[stderr]` or error text. Agents that never ask a permission for `ls` (they run it without asking): set `PROMPT` to something that needs one, or say so.

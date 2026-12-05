# How to re-check the ACP client with real agents (test guide, 2026-12-06 0048)

> **Changed after the owner's second run** (2026-12-06, #39): `--cancel` now fires **300 ms** after the answer starts (Claude wrote the 300 numbers in under two seconds), and its default prompt asks for a long story; the `[cancel]` line says *the answer has started streaming*. The commands are unchanged.

Replaces part 1 of the guide of 2026-12-05 23:24 (and the guide of 2026-12-05 20:36), after the owner's first run: `mm` has no `-w` option (it belongs to `sbx env exec`), and Claude in `bypassPermissions` mode never asks a permission, so the cancel test needs a long answer. It applies to `main` after this fix of #39; it is not edited afterwards.

`--workdir` is where the agent starts inside its sandbox and the folder of its session: the agent's workspace (`agents/<name>/workspace` for Claude, Codex and Antigravity; the folder itself for mini-me).

## 1. Handshake and one turn

```bash
cargo run -p sidekicks-acp --example acp_check -- --workdir agents/claude/workspace agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- --workdir agents/mini-me agents/mini-me mm --acp
```

Expected: `agent: AgentInfo { … }`, the answer, `[turn ended] Ok(EndTurn)`, `[closed] Ok(())`. For mini-me, a `[permission]` line too if it asks before running `ls` (it is allowed).

## 2. Cancel

```bash
cargo run -p sidekicks-acp --example acp_check -- --cancel --workdir agents/claude/workspace agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- --cancel --workdir agents/mini-me agents/mini-me mm --acp
```

The prompt asks for 300 numbers then `ls`. Expected: numbers streaming, then `[cancel] sending session/cancel: …` — *the answer has streamed for two seconds* (Claude) or *a permission is open* (an agent that asks) — then `[turn ended] Ok(Cancelled)`, and, after a permission, only then `[permission] answered late…`.

## What to report on #39

The `agent:`, `[cancel]` and `[turn ended]` lines of the four runs, and any error. `Ok(EndTurn)` after a `[cancel]` line means the agent ignored the cancel.

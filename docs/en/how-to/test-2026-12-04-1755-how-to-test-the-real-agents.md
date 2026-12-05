# How to test the real agents with the ACP probe

> **Superseded (2026-12-04 18:20)** by [How to test the real agents with `sbx env`](test-2026-12-04-1820-how-to-test-the-real-agents-with-sbx-env.md): the commands below use `sbx exec` and a sandbox name; the project now starts everything from each agent's `sbxenv.yaml` with `sbx env`.

> **Test guide — 2026-12-04 17:55 CET**, for the repository at commit `074f724` (branch `20-store-spike`, which carries `spikes/acp-probe` with `ACP_CWD`). It follows [How to test the spikes](test-2026-12-04-1650-how-to-test-the-spikes.md), whose commands for the real agents lack `ACP_CWD` and fail with `cwd does not exist on the machine running the agent`; use this guide for them. When the probe or the agents change, write a new `test-<date>-<time>-…` file.

This guide shows how to run the ACP probe (issue #19, ADR 0003) against each demo agent of `agents/`: Claude, Antigravity, Codex and mini-me. Each agent runs in its own Docker sandbox; the probe starts it with `sbx exec -i <sandbox> <program>`, speaks ACP (`initialize`, `session/new`, one prompt) and prints what came back. It is for the people who develop Sidekicks, on a machine where `sbx` is installed (the development sandbox has none).

## What you check

| Agent | Folder | Sandbox name | Program | Status |
| --- | --- | --- | --- | --- |
| Claude | `agents/claude` | `claude` | `claude-agent-acp` | **works** (2026-12-04, macOS: protocol 1, streamed text, `EndTurn`) |
| Antigravity | `agents/antigravity` | `antigravity` | `agy acp` | to run |
| Codex | `agents/codex` | `codex` | `codex-acp` | to run (program name taken from issue #19, not yet run) |
| mini-me | `agents/mini-me` | **`developer-sbx`** (the `name:` of its `sbxenv.yaml`, not the folder name) | `mm …` | to run; the exact arguments are **not verified** (see below) |

## The rule that makes or breaks a run

The agent runs **inside** the sandbox and checks that the working directory named in `session/new` exists **there**. The probe therefore needs `ACP_CWD`, the agent's workspace as an **absolute path without `..`**. The sandbox mounts that folder at the same path as on your computer. A relative path, the probe's own folder, or a path through `..` is refused with `Invalid params: cwd does not exist on the machine running the agent`.

For `claude`, `codex` and `antigravity` the workspace is `<repository>/agents/<name>/workspace` (`workspace: ./workspace` in their `sbxenv.yaml`; `sbx env create` creates the folder). For mini-me it is `<repository>/agents/mini-me` itself (`workspace: .`).

## Before you start (once)

1. **Variables.** From any folder inside the repository:

   ```bash
   REPO=$(git rev-parse --show-toplevel)
   echo "$REPO"        # an absolute path, no `..`
   ```

2. **Build the probe** (also checks that the toolchain works):

   ```bash
   cd "$REPO/spikes/acp-probe" && cargo build -q
   ```

3. **Keys.** Each agent needs the key of its provider, stored with `sbx secret set <service>`; the domains it is injected for are in each `sbxenv.yaml` (`bindings:`): Claude `anthropic`, Codex `openai`, Antigravity `google`. Where an agent also declares an OAuth login (`oauth:` in the bindings), a key may not be enough: if the first prompt answers with an authentication error, log in the way the agent's kit documents and report what it took.

Every run below is the same four steps: **create** the sandbox, **run** the probe, **read** the report, **remove** the sandbox.

## Claude (reference run)

```bash
cd "$REPO/agents/claude" && sbx env create --force
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx exec -i claude claude-agent-acp
```

Expected: `agent_name: Some("@agentclientprotocol/claude-agent-acp")`, `protocol_version: 1`, a few `chunks`, `stop_reason: Some("EndTurn")`, and the answer under `--- answer ---`.

## Antigravity (`agy acp`)

```bash
cd "$REPO/agents/antigravity" && sbx env create --force
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/antigravity/workspace" cargo run -q -- sbx exec -i antigravity agy acp
```

Expected: the same four things as for Claude, with the agent's own name. If `agy acp` is not the right program, `sbx exec antigravity agy --help` lists its commands.

## Codex (`codex-acp`)

```bash
cd "$REPO/agents/codex" && sbx env create --force
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/codex/workspace" cargo run -q -- sbx exec -i codex codex-acp
```

Expected: as above. `codex-acp` is the name given in issue #19 and is not confirmed: if the sandbox answers that the program does not exist, look at what the kit provides (`sbx exec codex ls /usr/local/bin`, or `sbx exec codex sh -c 'command -v codex codex-acp'`) and report the right name; it is the one thing missing from the project's records for this agent.

## mini-me

mini-me is handled apart (epic #118); here it is only a fourth agent that speaks ACP. Its sandbox is named **`developer-sbx`**, its workspace is the folder itself, and `.mm/` is mounted read-only over it.

1. **Create the sandbox**:

   ```bash
   cd "$REPO/agents/mini-me" && sbx env create --force
   ```

2. **Find the command that starts it in ACP mode** (not recorded in this repository). Ask the program:

   ```bash
   sbx exec developer-sbx mm --version
   sbx exec developer-sbx mm --help
   ```

   The creation assistant of the Go version runs `mm --acp-create …` (mm 1.0.9 or later), and `agents/mini-me/.mm/agent.yaml` has an `acp:` section (`name`, `title`), so the ACP flag is most likely `--acp`. The comment in its `sbxenv.yaml` adds that `mm` started with `sbx exec` finds `.mm/agent.yaml` on its own from the workspace, or is told with `-config`. Report the command that works.

3. **Run the probe** (replace the arguments with what step 2 showed; the line below is the likeliest, **not verified**):

   ```bash
   cd "$REPO/spikes/acp-probe"
   ACP_CWD="$REPO/agents/mini-me" cargo run -q -- sbx exec -i developer-sbx mm --acp
   ```

4. **The model.** `.mm/agent.yaml` uses the `llamacpp` provider with a local model (`unsloth/Qwen3.5-4B-GGUF:Q4_K_M`) and tries `http://host.docker.internal:9931/v1` when nothing answers in the sandbox. The first prompt may therefore be slow (model download) or fail with a connection error if no model server is reachable from the sandbox. That is a property of the agent, not of ACP: if `initialize` and `session/new` succeed and only the prompt fails, the protocol part is verified; report both outcomes.

## Ask for a permission request (any agent)

A plain greeting never asks for permission. Give the agent a prompt that makes it write a file, and read the `permissions` and `tool_calls` lists of the report:

```bash
cd "$REPO/spikes/acp-probe"
PROMPT="Create a file hello.txt containing the word hi" \
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx exec -i claude claude-agent-acp
```

Use the sandbox name, program and `ACP_CWD` of the agent you test. Expected: a non-empty `permissions` list with the options the agent offered, or an agent that writes without asking (`yolo`-like settings, as in the mini-me file), and `hello.txt` in the agent's workspace folder afterwards (delete it). The probe answers permission requests itself; it has no mode yet to cancel a turn (`session/cancel`) against a real agent.

## Clean up

Remove each sandbox you created:

```bash
cd "$REPO/agents/<folder>" && sbx env rm --force
```

For mini-me the folder is `agents/mini-me` and the sandbox `developer-sbx`.

## What to report in #19

For each agent, in a comment or to Claude:

- the command that worked, with the program and its arguments;
- from the report: `agent_name`, `protocol_version`, how many `chunks`, `stop_reason`;
- the result of the permission prompt;
- the exact error text if a step failed, and where (create, `initialize`, `session/new`, prompt);
- the time of the first start (sandbox creation) and of the prompt;
- whether processes are left after the probe ends (`ps aux | grep "sbx exec"` on the host).

When Claude, Antigravity and Codex are reported, ADR 0003 can move from *proposed* to *accepted*; mini-me is not required for it.

## If something goes wrong

| Symptom | Cause and fix |
| --- | --- |
| `Invalid params: cwd does not exist on the machine running the agent` | `ACP_CWD` is missing, relative, or contains `..`. Use the absolute path shown above, and check the sandbox sees it: `sbx exec <sandbox> ls "$ACP_CWD"` |
| `sbx: command not found` or the sandbox does not exist | `sbx` is not installed here, or `sbx env create --force` was not run from the agent's folder. `sbx ls` lists the sandboxes |
| The program is not found in the sandbox | wrong program name: see the Codex section for how to look |
| An authentication or quota error from the model | the key is missing or invalid (`sbx secret set <service>`), or the agent needs its OAuth login |
| `unsupported ACP protocol version …` | the agent answers another version than 1: report the version in the message |
| Nothing happens for a long time | a sandbox is being created or a model downloaded: wait; `Ctrl-C` ends the probe, and `ps` shows if a child `sbx exec` is left |
| `cargo run` fails to fetch crates | the registry of your company needs its network: see "On a Mac" in [How to set up the development sandbox](set-up-the-development-sandbox.md) |

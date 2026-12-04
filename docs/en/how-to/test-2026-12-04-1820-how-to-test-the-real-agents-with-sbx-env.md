# How to test the real agents with `sbx env` and the ACP probe

> **Test guide — 2026-12-04 18:20 CET**, for the repository at commit `92ded80` (branch `20-store-spike`, which carries `spikes/acp-probe` with `ACP_CWD`). It replaces [the 17:55 guide](test-2026-12-04-1755-how-to-test-the-real-agents.md), which used `sbx exec` and a sandbox name; here everything starts from the `sbxenv.yaml` of each agent. When the probe or the agents change, write a new `test-<date>-<time>-…` file.

This guide shows how to run the ACP probe (issue #19, ADR 0003) against each demo agent of `agents/`: Claude, Antigravity, Codex and mini-me. The sandbox of an agent is described by the `sbxenv.yaml` in its folder, so the commands name that **folder**, not the sandbox: `sbx env create` builds it, `sbx env exec` runs a program in it, `sbx env rm` removes it. The probe starts the agent with `sbx env exec -i <folder> -- <program>`, speaks ACP (`initialize`, `session/new`, one prompt) and prints what came back. It is for the people who develop Sidekicks, on a machine where `sbx` is installed (the development sandbox has none).

## What you check

| Agent | Folder | Program | Status |
| --- | --- | --- | --- |
| Claude | `agents/claude` | `claude-agent-acp` | **works** (2026-12-04, macOS; first through `sbx exec -i`, then through `sbx env exec` as reported by the owner) |
| Antigravity | `agents/antigravity` | `agy acp` | **works** (reported by the owner, 2026-12-04) |
| Codex | `agents/codex` | `codex-acp` | **works** (reported by the owner, 2026-12-04) |
| mini-me | `agents/mini-me` | `mm --acp` | **works** with `-w <folder>` and the firewall rule of the mini-me section (report pasted, 2026-12-04) |

Which sandbox a command acts on is decided by the folder (a directory path means `<folder>/sbxenv.yaml`), so the sandbox names (`claude`, `developer-sbx`…) never appear. Without a folder, `sbx env` reads the `sbxenv.yaml` of the current directory; `--name` overrides the name.

## Two rules that make or break a run

1. **`ACP_CWD`.** The agent runs inside the sandbox and checks that the working directory named in `session/new` exists **there**. The probe sends `ACP_CWD`: the agent's workspace as an **absolute path without `..`**. The sandbox mounts that folder at the same path as on your computer. A relative path, the probe's own folder or a path through `..` is refused with `Invalid params: cwd does not exist on the machine running the agent`. For `claude`, `codex` and `antigravity` the workspace is `<repository>/agents/<name>/workspace` (`workspace: ./workspace`; `sbx env create` creates it); for mini-me it is `<repository>/agents/mini-me` itself (`workspace: .`).
2. **`-i`.** `sbx env exec` needs `-i` (keep stdin open) for the probe to write to the agent, and no `-t`: a terminal would mix the JSON-RPC lines with terminal handling. Everything before `--` is read by `sbx`, everything after it runs in the sandbox.

`sbx env` is documented as **experimental** and was verified by Docker against sbx 0.47.0 (`sbx --version` shows yours). Docker's page does not say that `sbx env exec` passes stdout through untouched, which is what the probe needs: this guide is how that gets checked.

## Before you start (once)

1. **Variables.** From any folder inside the repository:

   ```bash
   REPO=$(git rev-parse --show-toplevel)
   echo "$REPO"        # an absolute path, no `..`
   ```

2. **Build the probe** (also checks the toolchain): `cd "$REPO/spikes/acp-probe" && cargo build -q`.
3. **Keys.** Each agent needs the key of its provider, stored with `sbx secret set <service>`; the domains it is injected for are in each `sbxenv.yaml` (`bindings:`): Claude `anthropic`, Codex `openai`, Antigravity `google`. Where an agent also declares an OAuth login (`oauth:`), a key may not be enough: if the first prompt answers with an authentication error, log in the way the agent's kit documents and report what it took.
4. **See what a command would do** without doing it: `sbx env plan "$REPO/agents/claude"`.

Every run is the same four steps: **create**, **run the probe**, **read the report**, **remove**.

## Claude (reference run)

```bash
sbx env create --force "$REPO/agents/claude"
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/claude" -- claude-agent-acp
```

Expected: `agent_name: Some("@agentclientprotocol/claude-agent-acp")`, `protocol_version: 1`, a few `chunks`, `stop_reason: Some("EndTurn")`, and the answer under `--- answer ---`. Same as through `sbx exec -i`; if it differs, report the difference.

## Antigravity (`agy acp`)

```bash
sbx env create --force "$REPO/agents/antigravity"
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/antigravity/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/antigravity" -- agy acp
```

Expected: the same four things, with the agent's own name. If `agy acp` is not the right program: `sbx env exec "$REPO/agents/antigravity" -- agy --help`.

## Codex (`codex-acp`)

```bash
sbx env create --force "$REPO/agents/codex"
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/codex/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/codex" -- codex-acp
```

`codex-acp` is the name in issue #19 and is not confirmed. If the program is missing (`sbx` exits with 127), look at what the kit provides and report the right name — it is what the project's notes lack for this agent:

```bash
sbx env exec "$REPO/agents/codex" -- sh -c 'command -v codex-acp codex; ls /usr/local/bin'
```

## mini-me

mini-me is handled apart (epic #118); here it is a fourth agent that speaks ACP. Its workspace is its folder, and `.mm/` is mounted read-only over it.

1. **Create the sandbox**: `sbx env create --force "$REPO/agents/mini-me"`.
2. **The command that starts it in ACP mode is `mm --acp`** (confirmed by the owner, 18:35 CET). To see which version of `mm` the sandbox has: `sbx env exec "$REPO/agents/mini-me" -- mm --version`. Its configuration is `agents/mini-me/.mm/agent.yaml` (mounted read-only in the sandbox). The comment of its `sbxenv.yaml` says the kit's `mm` finds it on its own when it starts **in the workspace**, and that a program started with `exec` is told with `-config`. Docker does not document the directory `sbx env exec` starts in, so try the two variants in this order and report which one works.
3. **Run the probe**, variant A: start `mm` in the workspace with `-w`, so it finds `.mm/agent.yaml` itself:

   ```bash
   cd "$REPO/spikes/acp-probe"
   ACP_CWD="$REPO/agents/mini-me" cargo run -q -- sbx env exec -i -w "$REPO/agents/mini-me" "$REPO/agents/mini-me" -- mm --acp
   ```

   Variant B, if `mm` answers that it finds no configuration: name the file, as an absolute path:

   ```bash
   ACP_CWD="$REPO/agents/mini-me" cargo run -q -- sbx env exec -i "$REPO/agents/mini-me" -- mm --acp -config "$REPO/agents/mini-me/.mm/agent.yaml"
   ```

   Neither line has been run yet.
4. **The model server and the firewall.** `.mm/agent.yaml` uses the `llamacpp` provider with a local model, and the agent reaches the `llama-server` of your computer at `http://host.docker.internal:9931/v1`. Start `llama-server` on your computer (`curl -si http://localhost:9931/v1/models` must answer `200`), and **allow that port for this sandbox**, once:

   ```bash
   sbx policy allow network --sandbox developer-sbx localhost:9931
   ```

   Without it, the sandbox firewall refuses the connection (`sbx policy log developer-sbx` shows `localhost:9931 … No matching allow rule (default deny)`), and `mm` reports it as `llamacpp: authentication failed at http://host.docker.internal:9931/v1 — is $LLAMA_API_KEY set and valid?`. No key is needed: that message is misleading here. If `initialize` and `session/new` succeed and only the prompt fails, the protocol part is verified; report both.

## Ask for a permission request (any agent)

A plain greeting never asks for permission. Make the agent write a file and read the `permissions` and `tool_calls` lists of the report (replace the folder, program and workspace by those of the agent under test):

```bash
cd "$REPO/spikes/acp-probe"
PROMPT="Create a file hello.txt containing the word hi" \
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/claude" -- claude-agent-acp
```

Expected: a non-empty `permissions` list with the options the agent offered, or an agent that writes without asking (`yolo`-like settings, as in the mini-me file), and `hello.txt` in the workspace afterwards (delete it). The probe answers permission requests itself; it has no mode yet to cancel a turn (`session/cancel`) against a real agent.

## Clean up

```bash
sbx env rm --force "$REPO/agents/<folder>"
```

`--force` skips the confirmation and removes a sandbox that is running or in use. Global credential bindings stay unless you add `--prune-bindings`.

## What to report in #19

For each agent, in a comment or to Claude:

- the command that worked, with the program and its arguments;
- from the report: `agent_name`, `protocol_version`, how many `chunks`, `stop_reason`;
- the result of the permission prompt;
- the exact error text if a step failed, and where (create, `initialize`, `session/new`, prompt), with the exit status of `sbx` if it printed one;
- the time of the first start (sandbox creation) and of the prompt;
- whether processes are left after the probe ends (`ps aux | grep "sbx env exec"`);
- **whether the probe output is the same through `sbx env exec` as it was through `sbx exec -i`** (Claude).

When Claude, Antigravity and Codex are reported, ADR 0003 can move from *proposed* to *accepted*; mini-me is not required.

## If something goes wrong

| Symptom | Cause and fix |
| --- | --- |
| `Invalid params: cwd does not exist on the machine running the agent` | `ACP_CWD` is missing, relative, or contains `..`. Use the absolute path shown above and check the sandbox sees it: `sbx env exec "$REPO/agents/<folder>" -- ls "$ACP_CWD"` |
| `sbx` exits with 125 | `sbx` could not run the command, for example because the sandbox does not exist: run `sbx env create --force "$REPO/agents/<folder>"` |
| `sbx` exits with 127 | the program is not in the sandbox: wrong name, see the Codex section |
| `sbx: command not found`, or `unknown command "env"` | `sbx` is not installed here, or its version is older than the `sbx env` commands: `sbx --version` |
| The probe hangs or prints garbage instead of a report | stdout of `sbx env exec` is not clean (a terminal was allocated, a prompt or progress text is mixed in): add `--no-input` and `--no-progress` after `exec` and report |
| An authentication or quota error from the model | the key is missing or invalid (`sbx secret set <service>`), or the agent needs its OAuth login |
| `unsupported ACP protocol version …` | the agent answers another version than 1: report the version in the message |
| `cargo run` fails to fetch crates | the registry of your company needs its network: see "On a Mac" in [How to set up the development sandbox](set-up-the-development-sandbox.md) |

## See also

- Docker: [Define and share your sandbox environment](https://docs.docker.com/learn/content/define-and-share-your-sandbox-environment/), and the reference pages of [`sbx env exec`](https://docs.docker.com/reference/cli/sbx/env/exec/), [`create`](https://docs.docker.com/reference/cli/sbx/env/create/), [`run`](https://docs.docker.com/reference/cli/sbx/env/run/) and [`rm`](https://docs.docker.com/reference/cli/sbx/env/rm/).
- [ADR 0003 — ACP client](../../adr/0003-acp-client-library.md).

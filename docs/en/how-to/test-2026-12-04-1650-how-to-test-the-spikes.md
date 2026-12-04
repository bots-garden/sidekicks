# How to test the spikes

> **Test guide — 2026-12-04 16:50 CET.** It describes the repository at commit `7f9f086` (branch `22-yaml-spike`, which carries the three spikes: #18 zgui, #19 ACP, #22 YAML). When the spikes change, write a new `test-<date>-<time>-…` file instead of editing this one, so each guide stays tied to the state it was checked against.

This guide shows how to run and check the three probes in `spikes/`: what to run, what you should see, and what only a person on a real machine can check. It is for the people who develop Sidekicks. The spikes are throw-away programs that back ADRs 0002, 0003 and 0004; they are not the application.

> **Superseded in part (2026-12-04 17:55).** The commands of the section "#19 — run the ACP probe on the real demo agents" lack `ACP_CWD` and fail; use [How to test the real agents](test-2026-12-04-1755-how-to-test-the-real-agents.md), which also gives the command of each agent. The rest of this guide is unchanged.

## What can be checked where

| Probe | ADR | In the sandbox (automated) | Needs you, on a real machine |
| --- | --- | --- | --- |
| `spikes/zgui-probe` (#18) | 0002, *proposed* | 3 headless tests | Open the window on macOS, Windows and Linux |
| `spikes/acp-probe` (#19) | 0003, *proposed* | 3 tests (fake agent, hand-written agent) | Run it on the demo agents with `sbx exec -i` |
| `spikes/yaml-probe` (#22) | 0004, *accepted* | 22 tests | Nothing required; macOS and Windows are optional |

Each probe is its **own Cargo workspace** (there is no root workspace yet, issue #23): always run `cargo` from inside the probe's folder, or pass `--manifest-path`.

## Before you start

1. **Check the sandbox.** From the repository root:

   ```bash
   scripts/setup-dev-env.sh --check
   ```

   It prints `everything is in place` and exits 0. If it lists something missing, run `scripts/setup-dev-env.sh` (it needs `sudo apt-get` and `cargo install`); the hosts to allow in the firewall are in [How to set up the development sandbox](set-up-the-development-sandbox.md).

2. **Know the cost of the first build.** The first `cargo test` of `zgui-probe` downloads the zgui crates from GitHub (`github.com` must be allowed) and compiles about two minutes. The other two probes build in seconds. Every later run is fast.

## Run all the automated tests

From the repository root:

```bash
for d in zgui-probe acp-probe yaml-probe; do
  echo "=== $d"
  (cd spikes/$d && cargo test 2>&1 | grep -E '^test |test result: .* [1-9][0-9]* passed|error|FAILED')
done
```

Expected, as measured on 2026-12-04 (Linux aarch64, Rust stable):

| Probe | Result | Time (warm) |
| --- | --- | --- |
| `zgui-probe` | `ecosystem`: 2 passed; `themed_card`: 1 passed | under 1 s |
| `acp-probe` | `scenario`: 3 passed | about 0.3 s |
| `yaml-probe` | `probe`: 22 passed | about 0.05 s |

Any `FAILED` or `error` line is a regression: read the full output of that probe (`cargo test` with no `grep`) before anything else.

### `zgui-probe`: what the 3 tests prove

They run without a display or a GPU, on the headless test kits of zgui.

| Test | What it proves |
| --- | --- |
| `a_themed_card_with_a_button_builds_and_can_be_inspected` | a `ThemeProvider` + `Card` + `Button` view mounts and its tree can be read (text, classes) |
| `the_editor_mounts_with_a_language` | `zgui-editor` mounts with a tree-sitter language (YAML) |
| `the_terminal_mounts_over_a_local_pty` | `zgui-terminal` mounts over a real PTY |

### `acp-probe`: what the 3 tests prove

They drive the ACP client of the `agent-client-protocol` crate against `src/bin/fake_agent.rs` and `tests/odd_agent.py`.

| Test | What it proves |
| --- | --- |
| `drives_the_whole_v1_lifecycle` | `initialize`, `session/new`, a streamed prompt, an unknown update kind (dropped, not fatal), an elicitation, a permission request, a client extension call, an unhandled method (`Method not found`), `session/cancel` while a permission is open, and a prompt that ends with a JSON-RPC error |
| `a_v1_client_refuses_an_agent_answering_another_version` | an agent that answers protocol version 0, 2 or 3 is refused with an error that names the version (needs `python3`) |
| `we_can_start_the_process_ourselves_with_a_working_directory` | the escape hatch: `ByteStreams` over a process Sidekicks starts itself, in a chosen directory |

### `yaml-probe`: what the 22 tests prove

Grouped by what they check (the names are those of `tests/probe.rs`):

| Group | Tests |
| --- | --- |
| The Go version's files | `every_valid_file_of_the_go_version_passes`, `every_invalid_file_of_the_go_version_is_reported_with_a_position`, `the_model_reads_every_valid_file` |
| Errors name the line, the key and a hint | `problems_name_the_line_the_key_and_a_hint`, `a_syntax_error_has_a_position_too`, `the_model_rejects_an_unknown_key_with_a_position_and_the_allowed_keys`, `the_schema_does_not_catch_duplicate_agent_names` |
| Editing keeps what the person wrote | `appending_changes_nothing_but_the_new_entry`, `appending_twice_gives_two_entries`, `the_new_entry_follows_the_indentation_of_the_file`, `crlf_files_stay_crlf`, `a_file_without_a_final_newline_is_handled`, `exotic_yaml_is_left_alone`, `tricky_values_survive_a_round_trip` |
| Empty and missing lists | `an_empty_flow_list_becomes_a_block_list`, `a_missing_agents_key_is_created` |
| Removing | `removing_an_agent_takes_its_name_out_of_the_channels`, `removing_the_last_agent_leaves_a_valid_file`, `the_comment_above_a_removed_entry_stays` (a known, accepted difference with Go) |
| Unsupported agents (CLAUDE.md, rule 9) | `unsupported_runtimes_load_and_are_flagged`, `unsupported_agents_of_a_go_era_file_are_left_byte_for_byte` |
| Durations | `humantime_reads_the_go_durations_of_the_schema` |

To run one test or one group: `cargo test <part of the name>` inside the probe's folder, for example `cd spikes/yaml-probe && cargo test crlf`. Add `-- --nocapture` to see what a test prints.

## Look at what the YAML probe does, by hand

The tests are the proof; these three commands let you *see* it. Run them in `spikes/yaml-probe`.

1. **Validate a file, with positions and hints.**

   ```bash
   cargo run -q --example check fixtures/invalid/unknown-key.yaml fixtures/invalid/bad-duration.yaml fixtures/valid/minimal.yaml
   ```

   Expected:

   ```text
   fixtures/invalid/unknown-key.yaml:5:5  [/agents/0/comand] unknown key `comand` did you mean `command`?
   fixtures/invalid/bad-duration.yaml:3:24  [/limits/stopIdleAgentsAfter] "ten minutes" does not match "^(0|([0-9]+(\.[0-9]+)?(ms|s|m|h))+)$"
   fixtures/valid/minimal.yaml: ok
   ```

   The format is `file:line:column  [path] message hint`. Point it at your own configuration to check it.

2. **Append an agent and compare with the original.**

   ```bash
   cargo run -q --example append fixtures/edit/rich.yaml | diff fixtures/edit/rich.yaml -
   ```

   The diff must show **only added lines** (`32a33,40`: eight `>` lines for `antigravity`) and no changed or removed line: comments, quotes and emoji of the original are untouched.

3. **Remove an agent.**

   ```bash
   cargo run -q --example remove fixtures/edit/rich.yaml codex | diff fixtures/edit/rich.yaml -
   ```

   Only the `codex` entry (`25,32d24`) and its name in the `agents` list of the channel (`[claude, codex]` becomes `[claude]`, trailing comment kept) change. Pick a name that exists in the file; an unknown name prints `ERROR: …`.

## Run the ACP probe against a fake agent

In `spikes/acp-probe`:

```bash
cargo build -q --bin fake_agent
cargo run -q -- target/debug/fake_agent
```

Expected: a `Report` followed by `--- answer ---` and a line that starts with `Hello world` and mentions `[tools: …]`, `[elicitation: Accept(…)]`, `[unknown method: Method not found: "_example/unknown"]` and `[permission: Selected(…)]`. The stop reason is `EndTurn`. This is the same agent the tests use, so it proves the probe's command line, not a real agent.

## Checks for the owner, on a real machine

These are the open points of ADR 0002 and ADR 0003. Nothing in the sandbox can do them (no display, no GPU, no `sbx`). Report each result in the issue named in the heading.

### #18 — open the zgui window on macOS, Windows and Linux

```bash
cd spikes/zgui-probe
cargo run
```

On a Linux desktop under X11 without a compositor, set `ZGUI_PLATFORM=winit` first. You need a Rust stable toolchain and, on Linux, the libraries listed in `scripts/setup-dev-env.sh`.

What you should see: a window with a themed card and a button whose counter goes up at each click, a YAML editor with highlighting, and a terminal in which you can type (`/bin/sh`, `cmd.exe` on Windows). Check on each system: the window opens, the theme follows the system light/dark setting, typing in the editor and in the terminal works, closing the window ends the process.

Report in #18: the system and its version, `rustc --version`, what worked, and the exact error if the window did not open (a `GpuUnavailable` error means a missing GPU driver, not a zgui bug). When all three systems are reported, ADR 0002 can move from *proposed* to *accepted*.

### #19 — run the ACP probe on the real demo agents

The probe speaks ACP to whatever command you give it. With the demo agents of `agents/`, that command is `sbx exec -i <sandbox> <program>`.

1. **Allow the agent's network and set its key** (once per agent; the hosts are in each `sbxenv.yaml`, the key is `sbx secret set <service>`, for example `anthropic`, `openai`, `google`).
2. **Create the sandbox** from the agent's folder:

   ```bash
   cd agents/claude
   sbx env create --force
   ```

3. **Run the probe** (adjust the path to the repository):

   ```bash
   cd <repo>/spikes/acp-probe
   cargo run -q -- sbx exec -i claude claude-agent-acp
   PROMPT="Name three colours." cargo run -q -- sbx exec -i claude claude-agent-acp
   ```

4. **Remove the sandbox** when done: `cd agents/claude && sbx env rm --force`.

The program to run is the one the agent's kit provides: `claude-agent-acp` for `claude` and `agy acp` for `antigravity` are the ones already used in this project; for `codex` and `mini-me` the program is **not recorded yet** — take it from the kit's documentation (mini-me: its own how-to; it is handled apart, epic #118, and is only a convenient second agent here).

What you should see: the agent's name, the protocol version it answered (**1**), the streamed text, and the stop reason `EndTurn`. Things worth reporting in #19:

- whether `sbx exec -i` carried the ACP stdio unchanged (the main unknown of ADR 0003);
- an agent that answers another protocol version (the probe fails with `unsupported ACP protocol version …`);
- how long the first start takes (sandbox creation is the slow part);
- whether the `sbx exec` process and the program inside end when the probe ends (`ps` on the host, `sbx exec <sandbox> ps` inside).

When claude, codex and antigravity are reported, ADR 0003 can be *accepted*.

## If something goes wrong

| Symptom | Cause and fix |
| --- | --- |
| `linker 'cc' not found` or a missing `*.so` while building | the C toolchain or a system library is missing: run `scripts/setup-dev-env.sh` |
| `HTTP 403` while `cargo` fetches `github.com/zortax/zgui` | the host is blocked: see the firewall section of [How to set up the development sandbox](set-up-the-development-sandbox.md) |
| `cargo test` of `zgui-probe` looks stuck | it is compiling (about two minutes the first time): let it finish, do not start a second copy |
| `a_v1_client_refuses…` fails with `python3: not found` | install Python 3: the test runs `tests/odd_agent.py` |
| `cargo run` in `acp-probe` prints the usage line | you gave no command: add one after `--` |
| `GpuUnavailable` when opening a window in the sandbox | expected: the sandbox has no GPU or display; open the window on a real machine (#18) |
| `sbx: command not found` in the development sandbox | expected: `sbx` runs on the host, not inside the sandbox |

## See also

- [ADR 0002 — UI stack](../../adr/0002-ui-stack.md), [ADR 0003 — ACP client](../../adr/0003-acp-client-library.md), [ADR 0004 — configuration YAML](../../adr/0004-configuration-yaml.md): what each probe decides and what it leaves unverified.
- [How to set up the development sandbox](set-up-the-development-sandbox.md).

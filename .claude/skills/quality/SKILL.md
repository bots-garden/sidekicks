---
name: quality
description: Audit and improve this Rust project's code quality. Runs the Rust checks (cargo fmt, clippy with warnings denied, tests, cargo-deny) and measures with qlty — lint issues, code smells, complexity — writes a timestamped Markdown report under .quality/, tracks progression across runs, and refactors until the quality gate passes. Sets qlty and the Rust tooling up on first use. Use when asked to check code quality, run a quality report, review technical debt, see whether quality is improving, run the quality gate, or clean up / refactor the codebase.
---

# Quality

Measure this project's code quality with [qlty](https://docs.qlty.sh), report it, and
refactor until the gate passes.

The measurement is a script, not a judgement call — run it, then act on what it says.
It is read-only with respect to the source tree (`qlty check` runs with `--no-fix`), so
measuring never quietly rewrites the code you are about to reason about.

## 1. Set up (only if needed)

The setup is self-healing; just run the script. It finds `qlty` (on `PATH`, or in
`~/.qlty/bin`), **installs it when it is missing**, checks that the workspace is a git
repository, and runs `qlty init --yes` when there is no `.qlty/qlty.toml` yet.

The installation is `scripts/install_qlty.sh`, next to the report script. Run it by
hand to install qlty without measuring anything (`QLTY_VERSION=0.674.0` pins a
version). Each step runs only when needed:

1. `xz`, which the official installer needs: `apt-get install xz-utils` on
   Debian/Ubuntu (through `sudo` when not root), `brew install xz` on macOS;
2. the official installer, `https://qlty.sh`, downloaded to a temporary file and run
   with `sh`: it puts qlty in `~/.qlty/bin`;
3. `~/.qlty/bin` on `PATH` for every later shell — one guarded line appended to
   `/etc/sandbox-persistent.sh` when that file exists (the sandbox's persistent
   environment, never a completion script), otherwise the line to add to the shell
   profile is printed.

If the installation fails, report its output and stop: do not try another way of
installing qlty. The usual cause in a sandbox is the network policy — the installer
needs `qlty.sh` and `qlty-releases.s3.amazonaws.com`; tell the user to allow them (see
the sandbox's network instructions). `--no-install` makes the report script fail
instead of installing.

**If the project vendors this kit** — a `kits/` directory holding the sources that get
installed into `~/.claude/` — add it to `exclude_patterns` in `.qlty/qlty.toml` on the
first run:

```toml
exclude_patterns = [
  # … the defaults qlty init wrote …
  "kits/**",   # the kit's own sources, including this skill's quality_report.py
]
```

This is **not** an exception to "do not game the gate" below. The reason is narrower and
holds regardless of what the numbers say: `quality_report.py` is the script that
*produces* the measurement, so leaving it in scope means measuring the instrument with
itself. Two of its findings are structurally unfixable — a script whose job is to run
`qlty` must import and call `subprocess`, which every Python security linter flags.

Two conditions make this legitimate rather than convenient, and both must hold:

- **It is the project's decision, not yours.** Say what the exclusion hides and why, and
  let the user choose. Adding it unilaterally is the forbidden move.
- **Write down what it hides.** Put the actual findings in a comment next to the pattern.
  Some of them are usually real defects in the script — over-complex functions, unused
  imports — and they should be fixed at the kit's source rather than forgotten. An
  exclusion that records what it silences stays honest; one that just makes a number
  drop is the start of the drift.

## 1b. The Rust gate of this project

Sidekicks is a Rust workspace (the zgui interface plus domain crates). Two layers make the gate,
and **both must pass**:

| Layer | Command | What it enforces |
| --- | --- | --- |
| Rust toolchain checks | `make check` | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (or `cargo nextest run`), `cargo deny check` (licences, advisories, duplicate and banned crates) |
| qlty measurement | `python3 .claude/skills/quality/scripts/quality_report.py --workspace .` | lint issues, code smells (duplication, complexity), metrics per file, trend over runs |

`make check` is the project's verification command; qlty is the *measurement* and the trend.
Run `make check` before and after every refactoring step: a green qlty report with a red
`cargo test` is not a pass.

**Tooling the gate needs.** The kits named in `sbxenv.*.yaml` bring the toolchains; an sbxenv file
cannot run commands, so **you** install the rest: run `scripts/setup-dev-env.sh --check`, then
`scripts/setup-dev-env.sh` when it reports something missing (idempotent; `sudo apt-get`,
`cargo install`, and this skill's own `install_qlty.sh`). The gate needs: `rustfmt` and `clippy` components, `cargo-deny`, `cargo-nextest`,
`qlty`, plus a C toolchain (`build-essential`, `pkg-config`) and the system libraries zgui links
(Wayland, X11/xkbcommon, Vulkan loader, fontconfig, …). A missing piece shows up as ``linker `cc`
not found`` or a `pkg-config` error: that is the environment, not the code — install it, do not
work around it.

**Toolchain.** The project builds on the pinned toolchain recorded in `rust-toolchain.toml`
(decided by the zgui spike: stable ≥ the `rust-version` of zgui, or zgui's pinned nightly). Do not
change the pin while refactoring.

**qlty on a Rust repository.** `qlty init` detects Rust and enables the matching plugins; check
what it chose with `qlty plugins list` and read `.qlty/qlty.toml` before trusting numbers. Pass
`--no-upgrade-check` to every qlty command. `cargo clippy` is also run by qlty; clippy findings
you see in `make check` and in the report are the same findings — fix them once.

**The only workspace-level clippy allows** are the two zgui's own `view!` macro requires
(`redundant_closure`, `too_many_arguments`: a component's props are its function arguments, and
`for row in move || rows()` reads as a redundant closure). They are declared once in
`[workspace.lints.clippy]` with a comment giving that reason. Any other `allow`, anywhere,
is a weakening of the gate: see "Do not game the gate" and ask the user.

**Generated and vendored code** is not measured and not hand-edited: `target/`, and any
generated bindings or assets directory the project names in `.qlty/qlty.toml` with a comment
saying what generates it.

## 2. Measure

From the project root:

```bash
python3 .claude/skills/quality/scripts/quality_report.py --workspace .
```

(The skill's folder: `.claude/skills/quality/` in a project that carries it,
`~/.claude/skills/quality/` when the kit installed it for every project.)

On a cold cache the first run takes several minutes: qlty downloads its plugin
definitions and the linter binaries. Subsequent runs are fast (the cache lives on a
persistent volume at `~/.qlty`).

The script:

- runs `qlty check --all`, `qlty smells --all`, and `qlty metrics --all`
- writes `.quality/report-<timestamp>.md` and `.quality/report-latest.md`
- appends one JSON line to `.quality/history.jsonl`
- prints the report to stdout
- **exits `0` if the gate passed, `1` if it failed, `2` on a tooling error**

Use the exit code as the loop condition. Do not re-derive the verdict yourself.

## 3. Read the report

The report contains:

| Section | What to do with it |
| --- | --- |
| **Gate violations** | The work list. Each line is a threshold that was breached. |
| **Lint issues** by level, top rules, most affected files | Where to start — but read the count correctly first, see below. |
| **Code smells** | Duplication and over-complex structure — these need real refactoring, not a formatter. |
| **Metrics** | `complex` / `cyclo` per file; the "Most complex files" table names refactoring targets. |
| **Trend** | Last 10 runs. This is how you show progression. |
| **Tooling notes** | Present only when a qlty invocation failed — investigate before trusting the numbers. |

### Read the count before you trust it

"Fix the highest-count rule first" is the right instinct and the wrong first step. A
count is `occurrences`, not `distinct problems`, and the two diverge badly in two common
cases:

- **One finding, repeated per manifest.** `osv-scanner` reports a dependency CVE once per
  `go.mod` / `package.json` it appears in. A monorepo with a dozen manifests turns one
  vulnerable version into a hundred-plus findings, and adding a three-line example
  manifest multiplies the total without degrading anything.
- **One finding, repeated per file.** A linter that fails to parse the language emits one
  finding per source file. That looks like the largest cluster in the report and is worth
  exactly nothing.

And before treating a *delta* as a regression: **re-run.** A count that moves while the
tree is untouched is measuring the tool, not the code. The usual cause is a linter
answering from its own partially-populated cache — qlty invokes several with
`--allow-parallel-runners`, and an invocation returning in a fraction of a second did
not re-analyse anything. That failure mode **under-reports**: the low number is the
wrong one, so it looks like an improvement.

When you suspect it, clear that linter's cache and run its binary directly, several
times, until the result is stable; `.qlty/out/invoke-*.yaml` records the exact command,
environment and duration qlty used. Work from that figure, not from the report, and say
in your report which number you trust and why. Remember too that **a gate threshold
pinned to an unstable measurement will trip on its own** — give it margin, and write
down that the margin is the tool's fault, so it gets removed rather than inherited.

So before picking a target, check **how many distinct rules and how many distinct files**
a count spans:

```bash
# qlty check has no --json; SARIF is the machine-readable form
qlty check --all --no-fix --no-upgrade-check --sarif > /tmp/qlty.sarif
```

Then group the results by `ruleId` and by file URI. A rule spanning many files with one
occurrence each, or many rules spanning the same short file list, means the count is
telling you about the *shape of the scan*, not the state of the code. Say so in your
report — a total nobody can interpret gets ignored, and then a real regression hides in
it.

## 4. Refactor until the gate passes

If the gate failed, refactor. Loop:

1. Pick the largest cluster of violations from the report (one rule, or one file).
2. Fix formatting mechanically first — `qlty fmt` handles it, and it clears a lot of
   noise cheaply:
   ```bash
   qlty fmt --all --no-upgrade-check
   ```
3. Fix the remaining issues by editing the code. For smells, prefer extracting a
   function or collapsing a duplicated block over suppressing the finding.
4. Verify nothing broke, using **this project's own** build and test commands (the
   `Makefile` is the authority).

   For this project the verification is **`make check`** (fmt, clippy with `-D warnings`,
   tests, cargo-deny). Focus first (`cargo test -p <crate>`), then run the whole of it. UI
   behaviour is verified with the headless zgui testkits, never by launching a window as the
   only evidence; if a change can only be seen in a real window, say that it was not
   exercised here rather than implying it passed.

   If the project has no tests for the code you refactored, say so in the report rather than
   letting a green build stand in as proof the refactoring was safe.
5. Re-run the measurement from step 2 and compare against the previous run.

Stop when any of these is true:

- **The gate passes.** Report the before/after numbers from the Trend table.
- **Five iterations have run.** Stop and report honestly: what improved, what remains,
  and why the rest is hard.
- **Two consecutive runs show no improvement.** You are stuck — stop and explain what
  the blocker is rather than churning the code.

Commit as you go, one focused commit per cluster of fixes, so the progression is
visible in git as well as in `.quality/history.jsonl`.

## Do not game the gate

The gate is only worth something if it is measuring the code. All of the following make
the number go down while making the project worse — never do them, even if the gate is
the only thing standing between you and "done":

- Adding `exclude_patterns`, disabling a plugin, setting a plugin to `mode = "monitor"`,
  or raising a threshold in `.qlty/qlty.toml`.
- Loosening `.quality/gate.json`.
- Deleting, skipping, or emptying tests.
- Adding blanket lint suppressions (`#[allow(...)]`, `#![allow(...)]`, `// qlty-ignore`) to silence a
  finding you could fix; or weakening `deny.toml`.

A narrowly-scoped suppression with a comment explaining why the finding is a false
positive is legitimate. If you believe a threshold is genuinely wrong for this project,
say so and let the user decide — do not change it yourself.

### The one plugin you may remove: a broken one

"Disabling a plugin" above means a plugin that *finds things you would rather not fix*. A
plugin that **analyses nothing** is a different object, and keeping it is not rigour: its
findings crowd out the ones that matter and make the total unreadable.

The two are indistinguishable from the report alone, so removal requires a **reproducible
diagnosis**, never an impression. Establish all four of these before touching the config:

1. **It is not the language version or a specific construct.** Put a trivially small,
   unambiguously valid file of that language in a *fresh* git repository, enable only
   that plugin, and run it. If a five-line hello-world fails, no source construct is to
   blame.
2. **It is not this project.** Same point — the probe repository shares nothing with the
   codebase under measurement.
3. **It is not the environment qlty gives plugins.** qlty runs plugins with a stripped
   environment (empty `PATH` and `HOME`). Run the plugin's own binary directly, with your
   full environment, on the same probe file. Read the invocation qlty used from
   `.qlty/out/invoke-*.yaml`, which records the exact `script`, `env` and `stderr`.
4. **It is not the plugin family.** If sibling plugins sharing the same runtime produce
   real findings, the failure is specific rather than environmental.

If all four hold, remove the plugin — and **write the diagnosis as a comment where you
removed it**, so the next session finds the evidence instead of re-adding it on instinct.
Note in your report which other tooling still covers that ground; if nothing does, the
answer is to replace the plugin, not merely to drop it.

`mode = "monitor"` is *not* the remedy here. It does not stop a plugin's findings from
counting; it only changes how they are surfaced. A broken plugin left in monitor mode
keeps polluting the total, which is how one ends up unnoticed for months.

**Do not encode "plugin X is broken" into this skill.** Such a failure belongs to one
version, one platform and one moment; a list of known-bad plugins ages badly and, worse,
tempts the next agent to skip the diagnosis. The method above is what belongs here — its
results belong in the project's own config and notes.

## Tuning the gate

Defaults are strict: zero error-level issues, zero warning-level issues, zero smells.
Override any subset by writing `.quality/gate.json`:

```json
{
  "max_error": 0,
  "max_warning": 0,
  "max_note": null,
  "max_smells": 0,
  "max_file_complexity": 60,
  "max_total_complexity": null
}
```

`null` disables a check. `max_file_complexity` flags individual files whose `complex`
metric exceeds the limit, which is the most useful knob for a codebase with existing
debt: it lets you hold the line on the worst files without demanding a perfect score
everywhere at once.

## Reference

- `qlty check --help`, `qlty smells --help`, `qlty metrics --help` for the full flag set;
  `cargo clippy --help`, `cargo deny --help`.
- Note `qlty check` has **no** `--json`; machine-readable output is `--sarif`.
- Pass `--no-upgrade-check` to every qlty command — the sandbox blocks its update host.
- Reports and history under `.quality/` are meant to be committed so progression
  survives sandbox recreation. Add `.quality/` to `.gitignore` if the user prefers them
  to stay local.

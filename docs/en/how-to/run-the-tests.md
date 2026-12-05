# How to run the tests

This guide is for people who develop Sidekicks. It assumes a machine prepared with `scripts/setup-dev-env.sh` (see [How to set up the development sandbox](set-up-the-development-sandbox.md)); on a Mac, the same script checks what is needed.

## Run everything before you push

```bash
make check
```

It runs, in this order, and stops at the first failure: `cargo fmt --check`, clippy on every crate with warnings denied, the licence header check, `cargo deny check`, then every test (Rust tests and the tests of the shell scripts). No test needs a real agent or the network.

Before merging, run `make verify`: it is `make check`, then the qlty measurement (`make quality`), which writes a report in `.quality/` and fails when a threshold of `.quality/gate.json` is not met (zero errors, warnings and smells; no file above complexity 60).

## Tests that need an agent

They never use a real agent: `sidekicks-testkit` provides `fake_agent()` (a fake ACP agent scripted by the text of the prompt, built with `cargo build --offline` the first time a test asks for it), `odd_agent(version)` (a small Python agent that answers any protocol version, so `python3` must be installed) and `FakeCommands` (shell scripts standing for `sbx` on a temporary `PATH`). The prompts the fake agent understands are listed in `sidekicks_testkit::prompts` (`cargo doc -p sidekicks-testkit --open`).

## Run only what you are working on

| You want to… | Run |
| --- | --- |
| test one crate | `cargo test -p sidekicks-config` |
| run one test by name | `cargo test -p sidekicks-config some_test_name` |
| check the architecture rules | `cargo test -p sidekicks-testkit --test layering` |
| check the licence headers | `make lint-headers` |
| format the code | `make fmt` |
| see every target | `make help` |

## When a check fails

- **`fmt-check` fails**: run `make fmt`, then look at the diff.
- **`layering` fails**: the message names the crate and the dependency (for example `sidekicks-config (layer 0) depends on sidekicks-store (layer 0)`). Remove the dependency, or, if the architecture really changes, update `LAYERS` in `crates/sidekicks-testkit/tests/layering.rs`, the [architecture page](../explanation/architecture.md) and the diagram together.
- **`lint-headers` fails**: add the header to the files it lists (see [the Makefile targets](../reference/make-targets.md#the-licence-header)).
- **`quality` fails**: read `.quality/report-latest.md`; its *Gate violations* section names what to fix. Fix the code: adding an exclusion to `.qlty/qlty.toml` or loosening `.quality/gate.json` needs the owner's agreement.
- **`deny` fails** on a licence or a source: the new dependency is not allowed by `deny.toml`. Say so in the pull request before widening the list.

## Variants

- On a Mac whose crates.io access goes through a company registry, connect to the network it needs first; otherwise cargo cannot download the crates.
- `cargo nextest run --workspace` is installed by the setup script and runs the Rust tests faster; doc-tests still need `cargo test --doc`.

## See also

- [Reference: the Makefile targets](../reference/make-targets.md)
- [The architecture of the workspace](../explanation/architecture.md)

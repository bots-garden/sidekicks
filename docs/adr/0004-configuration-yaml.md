# ADR 0004 — The configuration file: reading, validating and editing YAML

- **Status**: accepted (2026-12-04) — verified on Linux with the fixtures of the Go version; nothing runs on macOS or Windows yet (the stack is pure Rust, see "Not verified")
- **Date**: 2026-12-04
- **Issue**: [#22 — Spike: comment-preserving YAML edits and schema validation with line numbers](https://github.com/bots-garden/sidekicks/issues/22)
- **Replaces**: `gopkg.in/yaml.v3` (`yaml.Node`) and the Go JSON Schema validator of the Go version

## Context

The configuration is a YAML file that people edit by hand and that the assistants edit (add an agent, remove one). Three things are asked of it: **edits must keep the comments, the order and the quoting** of what the person wrote; **errors must name the line and the key**, in the language of the interface, with a "did you mean" hint for a mistyped key; and **a configuration written for the Go version must load as is**. The Go version re-encodes the whole document after an edit (`yaml.v3` keeps comments attached to nodes), validates it against `schema/config.schema.json` (kept as the shared contract), and finds positions from the node tree.

The spike (`spikes/yaml-probe`, own workspace, 22 tests in `tests/probe.rs`) tries the crates on the Go version's own fixtures: its four valid and fifteen invalid files (`fixtures/valid`, `fixtures/invalid`), its schema, plus files written for this spike (`fixtures/edit`): comments, quotes, emoji, flow and block lists, an empty `agents: []`, a missing `agents`, block scalars, an anchor and a merge key, a comment between entries.

## Decisions

### 1. Edit with `yaml-edit` (lossless tree), and re-read every result

[`yaml-edit`](https://crates.io/crates/yaml-edit) 0.3.x (Apache-2.0, built on `rowan`) parses the file into a lossless syntax tree and edits it in place: only the nodes touched change, everything else is the original text. Verified:

| Check | Result |
| --- | --- |
| Append an agent to a hand-written file with comments, quotes, emoji, flow and block lists | the **only** difference with the original is the 8 added lines (every original line is found, in order); `# comments`, `"Claude 🤖"`, `'single "quoted"'`, `sandbox: claude   # trailing` and `agents: [claude, codex]   # everybody` are intact |
| Emoji | written as is (`icon: 🚀`), never `\U0001F916` (the Go version needs a function to undo the escaping) |
| `agents: []` (flow) and a missing `agents` | both give a block list, as the Go version does |
| A Go-era file with `local` and `container` agents (`valid/runtimes.yaml`) | their entries are **byte for byte unchanged**: nothing is re-serialised, so the decision "an unsupported agent is never dropped or rewritten" (CLAUDE.md, rule 9) holds by construction, which the Go approach (decode, re-encode) cannot promise |
| Tricky text typed by a person (`true`, `no`, `null`, `~`, `0123`, `1e3`, `Q&A: yes/no #1`, a leading `-` or `#`, quotes and backslashes, two lines, `[not, a, list]`, `*alias`, an empty string, accents and CJK) | quoted when it needs to be; each one reads back **identical** through the reader |
| CRLF files, a file with no final newline, 4-space indentation, a list flush with its key, appending twice | the entry follows the file's style; line endings stay consistent; the result is valid |
| Block scalars (`\|`, `>-`), `&anchor` and `<<: *merge`, `---`, a comment between entries | untouched by an append and by a removal of another entry |
| Remove an agent, and its name from the `agents` of the channels | works; the trailing comment of the channel line is kept; removing the last agent leaves a valid file |

Rules that follow:

- **Every edit is followed by a re-read and a validation of the result, and nothing is written when it is invalid** (the same rule as the Go `AppendAgent`), so a wrong edit by the crate can never reach the file.
- `yaml-edit` is young: 12 versions from 0.1.0 to 0.3.6, `0.x`. The dependency is `yaml-edit = "0.3"` with `Cargo.lock` committed, and a bump is its own change (as for zgui, ADR 0002, and the ACP crate, ADR 0003). The fallback, if the crate is abandoned or breaks, is to splice text at the positions of a parser (`saphyr` and `marked-yaml` give them): not tried, noted.
- **A known difference with the Go version**: the comment *above* a removed entry stays (yaml.v3 removes it with the node). It becomes an orphan line; removing it needs the `rowan` trivia and is left to #35 if it matters.
- Unique agent names, channel members that exist, and the like are **not** in the schema: they stay in code (#33; the probe shows the schema accepts a duplicate name).

### 2. Validate with `jsonschema` against the Go version's schema, unchanged

[`jsonschema`](https://crates.io/crates/jsonschema) 0.64 validates `schema/config.schema.json` (draft 2020-12, with `$ref`, `if/then`, `pattern`, `uniqueItems`) as it is: **the four valid files pass and the fifteen invalid ones are all rejected**, so the schema stays the shared contract between the two versions. It is used with **`default-features = false`**: the default features resolve schemas over HTTP and pull a TLS stack (`aws-lc-sys`, a C build); the application needs neither. The whole YAML stack (this crate, `yaml-edit`, `serde_yaml_ng`, `humantime`) is about 80 crates, permissive licences (Apache-2.0, MIT, BSD-2-Clause, MIT-0, Unicode, Unlicense, Zlib; `r-efi` offers LGPL-2.1-or-later as one of three alternatives and is only used on UEFI targets, to be confirmed with the real `deny.toml`).

**Lines and keys.** The crate reports the JSON pointer of the failing value (`/agents/0/command`) and a typed kind (`ValidationErrorKind`: `AdditionalProperties { unexpected }`, `Required`, `Enum`, `Pattern`, `UniqueItems`, `FalseSchema`…), but no position. The position comes from the same `yaml-edit` tree: walk the pointer, read the node's byte range, turn it into a line and a column (about 60 lines in the probe). Checked: `comand` at 5:5 with the hint `did you mean 'command'?`, a bad duration at 3:24, a missing required key on its mapping at 3:5, a theme out of the enum at 3:10, and a YAML syntax error with its own line. An unknown key is reported **on the key**, one problem per unknown key.

**"Did you mean".** The allowed keys are read from the schema by following the instance path (and its `$ref`s); a Levenshtein distance of at most 2 picks the suggestion. It is the same rule as the Go version's `allowedKeys` and `suggestion`.

**Messages.** The crate's own texts are English only, and some are not for people (`False schema does not allow "oops"`, `has non-unique elements`). The messages in English and French (issue #33) are therefore a **catalogue keyed on the problem kind** (`ValidationErrorKind` plus the path), not the crate's strings. The catalogue is the work of #33, with the interface language of #37.

### 3. Read with `serde_yaml_ng` into a strict model

The reader is [`serde_yaml_ng`](https://crates.io/crates/serde_yaml_ng) 0.10 (the maintained fork of the archived `serde_yaml`; 3 releases so far; it uses `unsafe-libyaml`). The model is a set of structs with `#[serde(deny_unknown_fields)]` everywhere. **Strictness is two-layered**: the schema is the validator of record (it reports every problem at once, with positions and hints); `deny_unknown_fields` is the safety net behind it, so a key added to the schema but forgotten in the model fails loudly instead of being dropped (its error carries the line and the list of the allowed keys: `unknown field 'comand', expected one of …` at line 5). A test in #32 should check that the model and the schema allow the same keys.

`Runtime` reads `type` as an enum with the Go default `local`. All four valid files load, including `local` and `container` agents with their lifecycles; `Agent::is_supported()` is true only for `sbx`, and an agent with no `runtime` is not supported (the Go default is local). This is the shape the decision recorded in #32, #33, #35 and #45 needs.

**Durations.** `humantime::parse_duration` reads every form of the schema's pattern: `30s`, `10m`, `1h30m`, `1.5h`, `250ms` and a bare `0`. No home-made parser is needed.

### 4. Two YAML implementations: guard against divergence

Reading (`serde_yaml_ng`) and editing (`yaml-edit`) are two implementations of YAML. The probe's tests feed every edited file back through the reader and the schema, including the awkward scalars above, and found no divergence; the rule "re-read before writing" (decision 1) is what keeps it so in production.

## Not verified

- **macOS and Windows.** Everything is pure Rust and was run on Linux only. CRLF handling was tested with `\r\n` content on Linux.
- **Other crates were looked at, not tried**: `serde-saphyr` (3.0.0-rc.2, a release candidate, rich error rendering but no editing), `saphyr`/`marked-yaml` (parsers with positions, no comment-preserving edits), `serde_norway`, `boon` (another JSON Schema validator). The choice above is the one that passed the whole list, not a ranking of all candidates.
- Very large files, and `yaml-edit` behaviour on YAML it rejects: a syntax error is reported by the reader first, so the editor is never given such a file in the probe.
- Whether the schema, kept as is, still describes the configuration after the scope decisions (the `container` runtime is in the schema and stays accepted, as a flagged unsupported agent).

## Consequences

- `sidekicks-config` depends on `yaml-edit = "0.3"`, `jsonschema = { version = "0.64", default-features = false }`, `serde_yaml_ng = "0.10"`, `humantime = "2"`; `Cargo.lock` is committed and a bump is a deliberate change.
- `schema/config.schema.json` is copied unchanged from the Go version and kept as the contract (#33).
- `append_agent` and `remove_agent` are built on `yaml-edit` and re-validate their result (#35); the orphan comment above a removed entry is a known, accepted difference.
- The positions and hints code of the probe (`src/validate.rs`) and its fixtures are the seed of #33; the model (`src/model.rs`) is the seed of #32.
- `spikes/yaml-probe` stays as the seed of #32, #33 and #35 and is deleted by the last of them.

## Amendment 1 — 2026-12-05, implementation of #32

Two crates chosen by decision 3 are flagged by the RustSec database, and the quality gate refuses unmaintained crates (`deny.toml`, `unmaintained = "all"`):

- `serde_yaml_ng` depends on `unsafe-libyaml` (RUSTSEC-2024-0449, unmaintained). The reader is **`serde-saphyr` 2.2** instead, the alternative the advisory names: safe Rust, YAML 1.2 (so `yes` is text, as Go reads it). Decision 3 otherwise stands: strict model with `deny_unknown_fields`, schema as validator of record, and the model/schema parity test.
- `humantime` is unmaintained (RUSTSEC-2026-0542). Durations are read by **a small parser of the schema's own duration grammar** in `sidekicks-config` (`30s`, `10m`, `1h30m`, `1.5h`, `250ms`, `0`), tested on every form the Go files use. The sentence "No home-made parser is needed" of decision 3 no longer holds.

`yaml-edit` and `jsonschema` are unchanged. `serde-saphyr` brings `encoding_rs` (BSD-3-Clause, allowed), and `jsonschema` brings `borrow-or-share` (MIT-0, allowed).

## Amendment 2 — 2026-12-06, implementation of #35

- `append_agent` and `remove_agent` are in `sidekicks-config`, on `yaml-edit` as decided, each result validated with the loader before it is returned; the file variants write through `save`, so nothing invalid reaches the disk. The probe's tests moved to `crates/sidekicks-config/tests/edit.rs`; its `exotic.yaml` fixture now uses an anchor and an alias inside `agents` instead of a top-level `defaults` key the schema refuses. `spikes/yaml-probe` is deleted.
- The comment above a removed entry still stays (known difference, unchanged).
- The file is watched with **`notify` 8** (inotify, FSEvents, kqueue, ReadDirectoryChanges): the folder is watched, a burst of events is reloaded once 200 ms after the last one, as the Go version does. `notify` is CC0-1.0, allowed in `deny.toml` for that crate only, pending the owner's confirmation.

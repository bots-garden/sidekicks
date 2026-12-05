#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# Tests of check-license-headers.sh, each on a throwaway git repository.
# Usage: scripts/check-license-headers_test.sh (run by `make test`).

set -eu

script="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/check-license-headers.sh"
header="// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE"
failures=0

new_repo() {
  repo="$(mktemp -d)"
  git -C "$repo" init -q
}

expect() { # expect <description> <expected exit> <expected text in the output>
  local description="$1" expected_exit="$2" expected_text="$3" output exit_code=0
  output="$("$script" "$repo" 2>&1)" || exit_code=$?
  if [ "$exit_code" -ne "$expected_exit" ] || ! grep -qF -- "$expected_text" <<<"$output"; then
    echo "FAIL: $description (exit $exit_code, output: $output)"
    failures=$((failures + 1))
  else
    echo "ok: $description"
  fi
  rm -rf "$repo"
}

new_repo
printf '%s\n\nfn main() {}\n' "$header" >"$repo/main.rs"
printf '#!/bin/sh\n# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE\n' >"$repo/run.sh"
expect "files with the header pass" 0 "licence headers: ok"

new_repo
printf 'fn main() {}\n' >"$repo/main.rs"
expect "a Rust file without the header fails" 1 "missing licence header: main.rs"

new_repo
mkdir -p "$repo/crates/a"
printf '[package]\n' >"$repo/crates/a/Cargo.toml"
printf 'all:\n' >"$repo/Makefile"
expect "a manifest without the header fails" 1 "missing licence header: crates/a/Cargo.toml"

new_repo
printf '\n\n\n%s\n' "$header" >"$repo/late.rs"
expect "a header after the third line does not count" 1 "missing licence header: late.rs"

new_repo
mkdir -p "$repo/spikes/p" "$repo/agents/x" "$repo/crates/a/fixtures" "$repo/.claude"
for file in spikes/p/main.rs agents/x/run.sh crates/a/fixtures/c.yaml .claude/s.py git.sh Cargo.lock sbxenv.opus.yaml; do
  printf 'no header\n' >"$repo/$file"
done
printf 'no header\n' >"$repo/README.md"
expect "excluded paths and non-source files are skipped" 0 "licence headers: ok"

new_repo
printf 'target/\n' >"$repo/.gitignore"
mkdir -p "$repo/target"
printf 'fn generated() {}\n' >"$repo/target/out.rs"
expect "files ignored by git are skipped" 0 "licence headers: ok"

if [ "$failures" -gt 0 ]; then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "check-license-headers tests: ok"

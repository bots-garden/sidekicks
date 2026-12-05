#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# Tests of check-docs.sh, each on a throwaway docs folder.
# Usage: scripts/check-docs_test.sh (run by `make test`).

set -eu

script="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/check-docs.sh"
failures=0

# new_docs: a valid bilingual folder with one how-to page per language, both indexed.
new_docs() {
  docs="$(mktemp -d)"
  mkdir -p "$docs/en/how-to" "$docs/fr/how-to"
  echo "# Run" >"$docs/en/how-to/run.md"
  echo "# Lancer" >"$docs/fr/how-to/lancer.md"
  echo "- [Run](how-to/run.md)" >"$docs/en/README.md"
  echo "- [Lancer](how-to/lancer.md)" >"$docs/fr/README.md"
}

expect() { # expect <description> <exit code> <text in the output>
  local description="$1" expected_exit="$2" expected_text="$3" output exit_code=0
  output="$(bash "$script" "$docs" 2>&1)" || exit_code=$?
  if [ "$exit_code" -ne "$expected_exit" ] || ! grep -qF -- "$expected_text" <<<"$output"; then
    echo "FAIL: $description (exit $exit_code, output: $output)"
    failures=$((failures + 1))
  else
    echo "ok: $description"
  fi
  rm -rf "$docs"
}

new_docs
expect "matching languages pass" 0 "docs: ok"

new_docs
echo "# Extra" >"$docs/en/how-to/extra.md"
echo "- [Extra](how-to/extra.md)" >>"$docs/en/README.md"
expect "a page missing in one language fails" 1 "how-to: 2 page(s) in en, 1 in fr"

new_docs
echo "See [the English page](../../en/how-to/run.md)." >>"$docs/fr/how-to/lancer.md"
expect "a link to the other language fails" 1 "fr/how-to/lancer.md links to the en documentation"

new_docs
echo "- nothing" >"$docs/fr/README.md"
expect "a page missing from its index fails" 1 "fr/how-to/lancer.md is not listed in fr/README.md"

if [ "$failures" -gt 0 ]; then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "check-docs tests: ok"

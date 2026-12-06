#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# Tests of ci-mac.sh with stubbed `uname`, `gh`, `git` and `make`: nothing reaches GitHub and
# nothing is built. Each stub appends its arguments to calls.log.
# Usage: scripts/ci-mac_test.sh (run by `make test`).

# shellcheck disable=SC2016  # stub bodies are single-quoted on purpose: they expand in the stub, not here

set -eu

script="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/ci-mac.sh"
failures=0

# new_stubs: a folder of stubs on PATH. SYSTEM, MAKE_EXIT and the canned commit control them.
new_stubs() {
  stubs="$(mktemp -d)"
  log="$stubs/calls.log"
  stub uname 'echo "${SYSTEM:-Darwin}"'
  stub gh '
case "$*" in
  "repo view"*) echo bots-garden/sidekicks ;;
  "pr view"*) echo 1111111aaaa ;;
  "api repos/bots-garden/sidekicks/commits/"*) echo 2222222bbbb ;;
esac'
  # `git worktree add … <dir> <commit>` creates the folder, as the real one does.
  stub git 'if [ "$1" = worktree ]; then mkdir -p "$5"; fi'
  stub make 'exit "${MAKE_EXIT:-0}"'
  export SIDEKICKS_CI_DIR="$stubs/ci/worktree"
}

stub() { # stub <name> <body>
  printf '#!/usr/bin/env bash\necho "%s $*" >> "%s"\n%s\n' "$1" "$log" "$2" >"$stubs/$1"
  chmod +x "$stubs/$1"
}

expect() { # expect <description> <exit code> <text in the output> <call in calls.log, or "(no gh)"> [args…]
  local description="$1" expected_exit="$2" expected_text="$3" expected_call="$4" output exit_code=0
  shift 4
  output="$(PATH="$stubs:/usr/bin:/bin" bash "$script" "$@" 2>&1)" || exit_code=$?
  local calls
  calls="$(cat "$log" 2>/dev/null || true)"
  local called=true
  if [ "$expected_call" = "(no gh)" ]; then
    ! grep -q '^gh ' <<<"$calls" || called=false
  elif ! grep -qF -- "$expected_call" <<<"$calls"; then
    called=false
  fi
  if [ "$exit_code" -ne "$expected_exit" ] || ! grep -qF -- "$expected_text" <<<"$output" || [ "$called" = false ]; then
    echo "FAIL: $description (exit $exit_code, output: $output, calls: $calls)"
    failures=$((failures + 1))
  else
    echo "ok: $description"
  fi
  rm -rf "$stubs"
}

new_stubs
expect "no argument prints the usage" 2 "usage: scripts/ci-mac.sh" "(no gh)"

new_stubs
SYSTEM=Linux expect "another system than macOS is refused before any call to GitHub" 2 "macOS only" "(no gh)" 42

new_stubs
expect "a passing pull request posts pending, then success, on its commit" 0 "passed — status ci/macos = success" \
  "statuses/1111111aaaa -f state=success -f context=ci/macos" 42
new_stubs
expect "a pull request is fetched by its pull ref" 0 "passed" "git fetch --quiet origin refs/pull/42/head" 42
new_stubs
expect "a pending status is posted before make verify runs" 0 "passed" "state=pending" 42

new_stubs
MAKE_EXIT=2 expect "a failing pull request posts failure and fails" 1 "failed — status ci/macos = failure" \
  "statuses/1111111aaaa -f state=failure" 42

new_stubs
expect "a branch is resolved through the commits API" 0 "passed" "statuses/2222222bbbb -f state=success" 59-code-blocks

new_stubs
mkdir -p "$SIDEKICKS_CI_DIR"
expect "an existing CI worktree is reused, its build cache kept" 0 "passed" "clean --quiet -fd" 42

if [ "$failures" -gt 0 ]; then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "ci-mac tests: ok"

#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# Tests of setup-dev-env.sh (issue #120) on a simulated macOS and Debian: each case runs the script
# with an empty HOME and a PATH whose first folder holds stubs of uname, xcode-select, dpkg, cargo
# and the cargo tools, so nothing is installed and no network is used.
# Usage: scripts/setup-dev-env_test.sh (run by `make test`).

# shellcheck disable=SC2016  # stub bodies are single-quoted on purpose: they expand in the stub, not here

set -eu

script="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/setup-dev-env.sh"
failures=0

# new_case <os>: a fresh HOME and stub folder; the OS is what the stub `uname -s` answers.
new_case() {
  work="$(mktemp -d)"
  stubs="$work/stubs"
  mkdir -p "$stubs" "$work/home"
  stub uname "echo $1"
}

# stub <name> <body>: a command in the stub folder that runs <body>.
stub() {
  printf '#!/bin/sh\n%s\n' "$2" >"$stubs/$1"
  chmod +x "$stubs/$1"
}

# The usual healthy machine: tools present, cargo answers every `--version`, installs succeed.
healthy_tools() {
  stub xcode-select 'exit 0'
  stub cargo-deny 'exit 0'
  stub cargo-nextest 'exit 0'
  stub qlty 'exit 0'
  stub cargo 'exit 0'
}

# run <args...>: runs the script, keeps its exit code and its output.
run() {
  exit_code=0
  output="$(HOME="$work/home" PATH="$stubs:/usr/bin:/bin" bash "$script" "$@" 2>&1)" || exit_code=$?
}

# expect <description> <exit code> <text that must appear> [<text that must not appear>]
expect() {
  local description="$1" expected_exit="$2" present="$3" absent="${4:-}"
  if [ "$exit_code" -ne "$expected_exit" ] || ! grep -qF -- "$present" <<<"$output" ||
    { [ -n "$absent" ] && grep -qF -- "$absent" <<<"$output"; }; then
    echo "FAIL: $description (exit $exit_code)"
    printf '    %s\n' "${output//$'\n'/$'\n'    }"
    failures=$((failures + 1))
  else
    echo "ok: $description"
  fi
  rm -rf "$work"
}

new_case Darwin
healthy_tools
run --check
expect "macOS, nothing missing: --check passes and prints no Linux package" 0 "everything is in place" "libfontconfig"

new_case Darwin
healthy_tools
rm "$stubs/cargo-deny" "$stubs/qlty"
run --check
expect "macOS --check reports cargo-deny when it is missing" 1 "cargo-deny missing" "Xcode"
new_case Darwin
healthy_tools
rm "$stubs/cargo-deny" "$stubs/qlty"
run --check
expect "macOS --check reports qlty when it is missing" 1 "qlty missing" "cargo-nextest missing"

new_case Darwin
healthy_tools
stub cargo '[ "$1" = clippy ] && exit 1; exit 0'
run --check
expect "macOS --check reports a missing clippy component, and only it" 1 "clippy missing" "rustfmt missing"

new_case Darwin
healthy_tools
stub xcode-select 'exit 2'
run --check
expect "macOS without the command line tools: --check stops and says how to install them" 1 "xcode-select --install"
new_case Darwin
healthy_tools
stub xcode-select 'exit 2'
run
expect "macOS without the command line tools: install mode stops too" 1 "xcode-select --install" "cargo-deny"

new_case Darwin
healthy_tools
rm "$stubs/cargo-deny"
stub cargo '[ "$1" = install ] && { echo "error: failed to get from registry socket-firewall" >&2; exit 101; }; exit 0'
run
# shellcheck disable=SC2088  # the literal text the script prints, not a path to expand
expect "a failed cargo install names the registry configuration" 1 "~/.cargo/config.toml"
new_case Darwin
healthy_tools
rm "$stubs/cargo-deny"
stub cargo '[ "$1" = install ] && exit 101; exit 0'
run
expect "a failed cargo install says not to bypass the registry and stops before the next tool" 1 "Do not bypass a registry" "cargo-nextest missing"

new_case Darwin
healthy_tools
rm "$stubs/cargo-nextest"
stub cargo '[ "$1" = install ] && { printf "#!/bin/sh\nexit 0\n" > "'"$stubs"'/$3"; chmod +x "'"$stubs"'/$3"; }; exit 0'
run
expect "macOS install mode installs a missing cargo tool" 0 "done — run it again with --check"

new_case Linux
healthy_tools
stub dpkg 'exit 0'
run --check
expect "Debian, every package installed: --check passes" 0 "everything is in place"
new_case Linux
healthy_tools
stub dpkg '[ "$2" = libvulkan-dev ] && exit 1; exit 0'
stub pkg-config 'exit 1'
run --check
expect "Debian --check lists a missing system package" 1 "system packages missing: libvulkan-dev"

new_case Linux
healthy_tools
stub dpkg 'exit 1'
stub pkg-config '[ "$1" = --exists ]'
stub cc 'exit 0'
stub make 'exit 0'
stub xz 'exit 0'
run --check
expect "Debian with the sbx kit: unpacked libraries count although dpkg does not know them" 0 "everything is in place"
new_case Linux
healthy_tools
stub dpkg 'exit 1'
stub pkg-config '[ "$1" = --exists ] && [ "$2" != vulkan ]'
stub cc 'exit 0'
stub make 'exit 0'
stub xz 'exit 0'
run --check
expect "Debian with the sbx kit: a library whose pkg-config module is missing is listed" 1 "system packages missing: libvulkan-dev"

if [ "$failures" -gt 0 ]; then
  echo "$failures test(s) failed" >&2
  exit 1
fi
echo "setup-dev-env tests: ok"

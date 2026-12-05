#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# check-license-headers.sh — every hand-written source file carries the one-line licence header
# in its first three lines (decided in issue #26). Ported from the Go project's script.
#
# Usage: scripts/check-license-headers.sh [repository root]
# Exits 1 and lists the files without the header; exits 0 and prints "licence headers: ok".
#
# The header, with the comment syntax of the file:
#   // Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE      (Rust)
#   # Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE       (shell, TOML, YAML…)
#
# Checked: the files git knows (tracked, or new and not ignored) with a source extension.
# Not checked, on purpose:
#   - generated files: Cargo.lock
#   - throwaway probes: spikes/ (each deleted by the issue that consumes it)
#   - third-party content: agents/ (the owner's demo agents)
#   - test data: */fixtures/*, */testdata/*
#   - the sandbox definitions: sbxenv.*.yaml (one is mounted read-only in the sandbox)
#   - the owner's personal script at the root: git.sh
#   - kit files and records: .claude/, .memory/, .quality/, .qlty/

set -eu

root="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
marker="MIT License, see LICENSE"

is_source() {
  case "$1" in
    *.rs | *.sh | *.py | *.toml | *.yml | *.yaml | Makefile | */Makefile | .editorconfig) return 0 ;;
  esac
  return 1
}

is_excluded() {
  case "$1" in
    Cargo.lock | */Cargo.lock) return 0 ;;
    spikes/* | agents/*) return 0 ;;
    */fixtures/* | */testdata/*) return 0 ;;
    sbxenv.*.yaml) return 0 ;;
    git.sh) return 0 ;;
    .claude/* | .memory/* | .quality/* | .qlty/*) return 0 ;;
  esac
  return 1
}

missing=0
while IFS= read -r file; do
  is_source "$file" || continue
  is_excluded "$file" && continue
  [ -f "$root/$file" ] || continue
  if ! head -n 3 "$root/$file" | grep -qF "$marker"; then
    echo "missing licence header: $file"
    missing=$((missing + 1))
  fi
done < <(git -C "$root" ls-files --cached --others --exclude-standard)

if [ "$missing" -gt 0 ]; then
  echo "$missing file(s) without the licence header (see scripts/check-license-headers.sh)" >&2
  exit 1
fi
echo "licence headers: ok"

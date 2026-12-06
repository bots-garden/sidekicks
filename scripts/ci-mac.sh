#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# The local CI (ADR 0012): runs `make verify` on the Mac for a pull request or a branch, and
# reports the result to GitHub as the commit status `ci/macos`. A pull request is merged only
# once that status is `success` (CLAUDE.md).
#
# Usage: scripts/ci-mac.sh <pull request number | branch name>   (or `make ci PR=<n>`)
#
# The commit is checked out in a CI worktree kept at a fixed place, `SIDEKICKS_CI_DIR`
# (default ~/Library/Caches/sidekicks-ci/worktree): the working copy is never touched, and the
# build cache of the worktree is kept from one run to the next. The status is posted with `gh`,
# which holds the token: no settings file.

set -eu

readonly CONTEXT="ci/macos"

fail() { # fail <exit code> <message>
  echo "ci: $2" >&2
  exit "$1"
}

target="${1:-}"
[ -n "$target" ] || fail 2 "usage: scripts/ci-mac.sh <pull request number | branch name>"
[ "$(uname -s)" = "Darwin" ] || fail 2 "macOS only: the checks of Sidekicks run on the Mac (ADR 0012)"
command -v gh >/dev/null || fail 2 "gh is missing: install the GitHub CLI and run \`gh auth login\`"

repository="$(gh repo view --json nameWithOwner --jq .nameWithOwner)"
if [[ "$target" =~ ^[0-9]+$ ]]; then
  commit="$(gh pr view "$target" --json headRefOid --jq .headRefOid)"
  refspec="refs/pull/$target/head"
else
  commit="$(gh api "repos/$repository/commits/$target" --jq .sha)"
  refspec="refs/heads/$target"
fi
[ -n "$commit" ] || fail 2 "no commit found for $target"

status() { # status <state> <description>
  gh api --silent -X POST "repos/$repository/statuses/$commit" \
    -f state="$1" -f context="$CONTEXT" -f description="$2"
}

worktree="${SIDEKICKS_CI_DIR:-$HOME/Library/Caches/sidekicks-ci/worktree}"
git fetch --quiet origin "$refspec"
if [ -d "$worktree" ]; then
  git -C "$worktree" checkout --quiet --force --detach "$commit"
  # Untracked files go, ignored ones (target/) stay: the build cache is kept.
  git -C "$worktree" clean --quiet -fd
else
  mkdir -p "$(dirname "$worktree")"
  git worktree add --quiet --detach "$worktree" "$commit"
fi

echo "ci: make verify on ${commit:0:7} ($target) in $worktree"
status pending "make verify is running on macOS"
started=$SECONDS
if (cd "$worktree" && make verify); then
  minutes=$(((SECONDS - started + 59) / 60))
  status success "make verify passed on macOS in ${minutes} min"
  echo "ci: ${commit:0:7} passed — status $CONTEXT = success"
else
  status failure "make verify failed on macOS: run make ci again after a fix"
  fail 1 "${commit:0:7} failed — status $CONTEXT = failure"
fi

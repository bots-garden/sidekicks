#!/usr/bin/env bash
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
#
# check-docs.sh — the English and French documentation stay in step (issue #100):
#   - each Diátaxis folder (tutorials, how-to, reference, explanation) has as many pages in
#     docs/en as in docs/fr;
#   - a page never links to the other language (cross-links stay inside one language);
#   - every page of a language is listed in that language's README.md.
#
# Usage: scripts/check-docs.sh [docs folder]   (default: the repository's docs/)
# Exits 1 and lists the problems; prints "docs: ok" otherwise.

set -eu

docs="${1:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)/docs}"
problems=0

problem() {
  echo "$1"
  problems=$((problems + 1))
}

count_pages() {
  if [ -d "$1" ]; then
    find "$1" -maxdepth 1 -name '*.md' | wc -l | tr -d ' '
  else
    echo 0
  fi
}

for quadrant in tutorials how-to reference explanation; do
  en=$(count_pages "$docs/en/$quadrant")
  fr=$(count_pages "$docs/fr/$quadrant")
  [ "$en" -eq "$fr" ] || problem "$quadrant: $en page(s) in en, $fr in fr"
done

for pair in "en fr" "fr en"; do
  set -- $pair
  language="$1"
  other="$2"
  [ -d "$docs/$language" ] || continue
  while IFS= read -r page; do
    if grep -Eq "\]\([^)]*(\.\./)+$other/" "$page"; then
      problem "${page#"$docs"/} links to the $other documentation"
    fi
    relative="${page#"$docs/$language"/}"
    if [ "$relative" != "README.md" ] && ! grep -qF "($relative)" "$docs/$language/README.md"; then
      problem "$language/$relative is not listed in $language/README.md"
    fi
  done < <(find "$docs/$language" -name '*.md' | sort)
done

if [ "$problems" -gt 0 ]; then
  echo "$problems documentation problem(s)" >&2
  exit 1
fi
echo "docs: ok"

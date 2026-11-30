#!/usr/bin/env bash
# Fetch the corpus: clone each included repository at its pinned commit into
# corpus/.cache/<owner>__<repo>, checking out only the bundle directories and
# the licence files (sparse, blobless, depth 1). Safe to re-run: a repository
# already at its pinned commit is skipped.
#
# The downloaded files are third-party, untrusted data. This script only reads
# them with git; it never runs anything from them (git hooks are not cloned,
# Git LFS smudging is off).
#
# Usage: corpus/fetch.sh [owner/repo ...]   # default: every included repository
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
manifest="$here/manifest.json"
cache="$here/.cache"
mkdir -p "$cache"

export GIT_TERMINAL_PROMPT=0 GIT_LFS_SKIP_SMUDGE=1
command -v jq >/dev/null || { echo "fetch.sh: jq is required" >&2; exit 2; }

repos=$(jq -r '.bundles[] | select(.status == "included") | .repository' "$manifest" | sort -u)
if [ "$#" -gt 0 ]; then
  wanted=$(printf 'https://github.com/%s\n' "$@")
  repos=$(comm -12 <(echo "$repos") <(echo "$wanted" | sort -u))
fi

failed=0
for url in $repos; do
  name="${url#https://github.com/}"
  dir="$cache/${name//\//__}"
  commit=$(jq -r --arg u "$url" '[.bundles[] | select(.repository == $u)][0].commit' "$manifest")
  mapfile -t paths < <(jq -r --arg u "$url" \
    '.bundles[] | select(.repository == $u and .status == "included") | .path' "$manifest")

  # The pattern set this run wants; skip when the checkout already matches it.
  patterns=$(printf '/%s/\n' "${paths[@]}"; printf '%s\n' '/LICENSE*' '/LICENCE*' '/COPYING*' '/license*')
  if [ -d "$dir/.git" ] && [ "$(git -C "$dir" rev-parse HEAD 2>/dev/null)" = "$commit" ] \
     && [ "$(git -C "$dir" sparse-checkout list 2>/dev/null)" = "$patterns" ]; then
    echo "ok      $name @ ${commit:0:12}"
    continue
  fi

  echo "fetch   $name @ ${commit:0:12} (${#paths[@]} bundles)"
  rm -rf "$dir"
  mkdir -p "$dir"
  if ! (
    cd "$dir"
    git init -q
    git config core.hooksPath /dev/null
    git remote add origin "$url"
    git sparse-checkout set --no-cone --stdin <<<"$patterns"
    for attempt in 1 2 3 4; do
      git fetch -q --depth 1 --filter=blob:none origin "$commit" && break
      [ "$attempt" = 4 ] && exit 1
      sleep $((attempt * 5))
    done
    git -c advice.detachedHead=false checkout -q "$commit"
  ); then
    echo "FAILED  $name" >&2
    rm -rf "$dir"
    failed=$((failed + 1))
  fi
done

[ "$failed" = 0 ] || { echo "fetch.sh: $failed repositories failed" >&2; exit 1; }

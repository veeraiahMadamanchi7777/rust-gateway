#!/usr/bin/env bash
# Run the gateway's `validate` and `migrate-check` on every included bundle
# of corpus/manifest.json and write corpus/results.json.
#
# Fetch first (corpus/fetch.sh). The gateway is built with
# `cargo build --release -p gateway --features javascript` (so the
# Javascript policy is measured) unless GW_BIN names a binary.
# Raw outputs are kept in corpus/.cache/run/ (git-ignored).
#
# Nothing from the bundles is executed: they are only read by the gateway's
# loaders and by summarise.py.
#
# Usage: corpus/run.sh [results.json]
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
manifest="$here/manifest.json"
cache="$here/.cache"
out="${1:-$here/results.json}"
raw="$cache/run"

if [ -z "${GW_BIN:-}" ]; then
  (cd "$root" && cargo build --release -q -p gateway --features javascript)
  GW_BIN="$root/target/release/rust-gateway"
fi
command -v jq >/dev/null || { echo "run.sh: jq is required" >&2; exit 2; }

rm -rf "$raw"
mkdir -p "$raw"

i=0
missing=0
while IFS=$'\t' read -r id repo path; do
  i=$((i + 1))
  name="${repo#https://github.com/}"
  dir="$cache/${name//\//__}/$path"   # the cache directory is owner__repo
  n=$(printf '%04d' "$i")
  printf '%s\n' "$id" > "$raw/$n.id"
  if [ ! -d "$dir" ]; then
    missing=$((missing + 1))
    echo "missing: $id (run corpus/fetch.sh)" >&2
    continue
  fi
  set +e
  timeout 120 "$GW_BIN" validate "$dir" > "$raw/$n.validate.out" 2>&1
  echo $? > "$raw/$n.validate.rc"
  timeout 120 "$GW_BIN" migrate-check "$dir" > "$raw/$n.migrate.out" 2>&1
  echo $? > "$raw/$n.migrate.rc"
  set -e
done < <(jq -r '.bundles[] | select(.status == "included") | [.id, .repository, .path] | @tsv' "$manifest")

python3 -I "$here/summarise.py" "$manifest" "$cache" "$raw" "$out" \
  "$(cd "$root" && git rev-parse HEAD 2>/dev/null || echo unknown)"
echo "run.sh: $i bundles, $missing missing; wrote $out"

#!/usr/bin/env bash
# Enforces the project's size rules:
#   - no Rust source file over 200 lines (checked here)
#   - no function over 40 lines, no overly complex function (checked by clippy)
set -euo pipefail
cd "$(dirname "$0")/.."
limit=200
fail=0
while IFS= read -r file; do
  lines=$(wc -l < "$file")
  if [ "$lines" -gt "$limit" ]; then
    echo "too long: $file ($lines lines, limit $limit)"
    fail=1
  fi
done < <(find crates -name '*.rs' -not -path '*/target/*' | sort)
[ "$fail" -eq 0 ] || exit 1
echo "file sizes ok (limit $limit lines)"
cargo clippy --workspace --all-targets --quiet -- -D warnings
echo "function sizes and complexity ok"

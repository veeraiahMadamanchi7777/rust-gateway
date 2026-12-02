#!/usr/bin/env bash
# The check every step must pass before it is committed: all tests and
# scenarios, formatting, and the size rules. Prints the totals to compare
# with the baseline in docs/design/PLAN.md. The full log goes to
# target/check-all.log.
set -uo pipefail
cd "$(dirname "$0")/.."
export CARGO_INCREMENTAL=0
mkdir -p target
log=target/check-all.log
fail=0
cargo test --workspace > "$log" 2>&1 || fail=1
[ "$fail" -eq 0 ] && echo "tests: exit 0" || echo "tests: FAILED (see $log)"
grep "^test result" "$log" | awk '{p+=$4; f+=$6} END {print "unit and integration tests: passed", p+0, "failed", f+0}'
grep -E "^[0-9]+ scenarios \(" "$log" | sed 's/^/scenarios: /'
grep -E "^test .* FAILED|panicked at" "$log" | head -20
if cargo fmt --check > /dev/null 2>&1; then echo "fmt: ok"; else echo "fmt: FAILED (run cargo fmt)"; fail=1; fi
./scripts/check-sizes.sh 2>&1 | tail -15 || fail=1
exit "$fail"

#!/usr/bin/env bash
# Fixed-rate load test: the latency the gateway adds at several request
# rates, against the backend called directly, plus each setup's maximum
# throughput and the gateway's CPU and memory. Writes raw oha JSON to
# $OUT/raw and the table to $OUT/RESULTS.md.
#   benches/fixed-rate/run.sh [seconds] [rates]   (default: 15 "1000 5000 10000 20000")
# Needs nginx, redis-server and oha (cargo install oha). GW=<binary> runs
# another build (for before/after comparisons); OUT=<dir> writes elsewhere.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
secs="${1:-15}"
rates="${2:-1000 5000 10000 20000}"
out="${OUT:-$here/results}"
gw="${GW:-$root/target/release/rust-gateway}"
work="$(mktemp -d)"
export GW_ADMIN_TOKEN=bench
mkdir -p "$out/raw"
[ -n "${GW:-}" ] || cargo build --release -p gateway --manifest-path "$root/Cargo.toml" --quiet
# Cores: the gateway gets 0-1, oha 2, nginx and Redis 3 (when there are 4).
pin() { if [ "$(nproc)" -ge 4 ] && command -v taskset > /dev/null; then taskset -c "$1" "${@:2}"; else "${@:2}"; fi; }

source "$here/setup.sh"
start_backends
start_gateway memory 8080 9080
start_gateway redis 8081 9081
trap stop_all EXIT
key_memory="$(provision 9080 pass chain keyquota)"
key_redis="$(provision 9081 keyquota-redis)"

# name | URL | gateway pid ("-" for the backend) | API key
targets=(
  "direct|http://127.0.0.1:9000/forecast/paris|-|-"
  "pass|http://127.0.0.1:8080/pass/forecast/paris|${pids[memory]}|-"
  "chain|http://127.0.0.1:8080/chain/forecast/paris|${pids[memory]}|-"
  "keyquota|http://127.0.0.1:8080/keyquota/forecast/paris|${pids[memory]}|$key_memory"
  "keyquota-redis|http://127.0.0.1:8081/keyquota-redis/forecast/paris|${pids[redis]}|$key_redis"
)
for entry in "${targets[@]}"; do
  IFS='|' read -r name url pid key <<< "$entry"
  for rate in $rates max; do
    load "$name" "$url" "$pid" "$key" "$rate"
  done
done
python3 -I "$here/table.py" "$out/raw" "$secs" > "$out/RESULTS.md"
cat "$out/RESULTS.md"

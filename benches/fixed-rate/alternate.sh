#!/usr/bin/env bash
# Alternating unthrottled runs of two builds, to tell a real throughput
# difference from run-to-run noise. Each round starts fresh gateways of one
# build (file + memory, and Redis), provisions them as run.sh does, measures
# pass-through and the two API-key setups for $secs seconds each, stops
# them, then does the same for the other build; the order of the builds
# alternates from round to round. Writes $out/<label>-<round>-<setup>.json
# and prints one line per measurement.
#   GW_A=<binary> GW_B=<binary> benches/fixed-rate/alternate.sh [rounds] [seconds]
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
rounds="${1:-8}"
secs="${2:-10}"
out="${OUT:-$here/results/alternate}"
export GW_ADMIN_TOKEN=bench
mkdir -p "$out"
pin() { if [ "$(nproc)" -ge 4 ] && command -v taskset > /dev/null; then taskset -c "$1" "${@:2}"; else "${@:2}"; fi; }
source "$here/setup.sh"

measure() { # label round setup url key
  local args=(-c 100 -z "${secs}s" --no-tui --output-format json)
  [ "$5" != - ] && args+=(-H "x-api-key: $5")
  pin 2 oha -z 2s --no-tui -c 100 ${5:+-H "x-api-key: $5"} "$4" > /dev/null
  pin 2 oha "${args[@]}" "$4" > "$out/$1-$2-$3.json"
  python3 -I -c 'import json,sys; print(sys.argv[1], round(json.load(open(sys.argv[2]))["summary"]["requestsPerSec"]))' \
    "$1 round $2 $3" "$out/$1-$2-$3.json"
}

one() { # label binary round
  gw="$2"; work="$(mktemp -d)"
  start_backends
  start_gateway memory 8080 9080
  start_gateway redis 8081 9081
  local km kr
  km="$(provision 9080 pass keyquota)"; kr="$(provision 9081 keyquota-redis)"
  measure "$1" "$3" pass http://127.0.0.1:8080/pass/forecast/paris -
  measure "$1" "$3" keyquota http://127.0.0.1:8080/keyquota/forecast/paris "$km"
  measure "$1" "$3" keyquota-redis http://127.0.0.1:8081/keyquota-redis/forecast/paris "$kr"
  stop_all
}

for round in $(seq "$rounds"); do
  if [ $((round % 2)) -eq 1 ]; then
    one A "$GW_A" "$round"; one B "$GW_B" "$round"
  else
    one B "$GW_B" "$round"; one A "$GW_A" "$round"
  fi
done

#!/usr/bin/env bash
# A quick load test: nginx as a fixed backend, the gateway in front of it,
# and wrk as the load tool. Needs nginx and wrk installed.
#   benches/simple/run.sh [seconds]      (default 20)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
secs="${1:-20}"
work="$(mktemp -d)"
gw="$root/target/release/rust-gateway"
export GW_ADMIN_TOKEN=bench

cargo build --release -p gateway --manifest-path "$root/Cargo.toml" --quiet

cat > "$work/nginx.conf" <<CONF
worker_processes 1; pid $work/nginx.pid; error_log /dev/null;
events { worker_connections 4096; }
http { access_log off; keepalive_requests 10000000;
  server { listen 127.0.0.1:9000 reuseport;
    location / { default_type application/json; return 200 '{"city":"paris","temp":21,"unit":"C"}'; } } }
CONF
cat > "$work/gateway.yaml" <<CONF
organization: acme
traffic: {listen: 127.0.0.1:8080}
management: {listen: 127.0.0.1:9080, admin_token_env: GW_ADMIN_TOKEN}
data_dir: $work/data
store: {records: file, hot: memory}
environments: [test]
env_groups:
  - {name: default, hostnames: [localhost, 127.0.0.1], environments: [test]}
access_log: false
CONF

nginx -c "$work/nginx.conf"
"$gw" run --config "$work/gateway.yaml" > "$work/gateway.log" 2>&1 &
pid=$!
trap 'kill $pid 2>/dev/null || true; nginx -c "$work/nginx.conf" -s stop 2>/dev/null || true' EXIT
sleep 2
for proxy in pass chain; do
  "$gw" deploy "$here/$proxy" --env test --url http://127.0.0.1:9080 --org acme > /dev/null
done
sleep 1

load() {
  echo "== $1"
  wrk -t2 -c100 -d"${secs}s" --latency "$2" | grep -E "Requests/sec|50%|90%|99%|Non-2xx"
}
load "backend direct" http://127.0.0.1:9000/forecast/paris
load "gateway pass-through" http://127.0.0.1:8080/pass/forecast/paris
load "gateway policy chain" http://127.0.0.1:8080/chain/forecast/paris
echo "gateway peak memory: $(( $(grep VmHWM /proc/$pid/status | awk '{print $2}') / 1024 )) MB"

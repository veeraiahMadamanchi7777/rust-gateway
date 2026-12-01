# Helpers for run.sh: backends, gateways, consumers and one measured run.
# Sourced; uses $work, $root, $gw, $secs, $out and pin().
declare -A pids

start_backends() {
  for port in 8080 8081 9000 9080 9081 6390; do
    if (exec 3<> "/dev/tcp/127.0.0.1/$port") 2> /dev/null; then
      echo "port $port is in use; stop what listens there first" >&2; exit 1
    fi
  done
  cat > "$work/nginx.conf" <<CONF
worker_processes 1; pid $work/nginx.pid; error_log /dev/null;
events { worker_connections 8192; }
http { access_log off; keepalive_requests 10000000;
  server { listen 127.0.0.1:9000 reuseport;
    location / { default_type application/json; return 200 '{"city":"paris","temp":21,"unit":"C"}'; } } }
CONF
  pin 3 nginx -c "$work/nginx.conf"
  pin 3 redis-server --port 6390 --save "" --appendonly no --daemonize yes \
    --pidfile "$work/redis.pid" > /dev/null
}

start_gateway() { # kind traffic-port management-port
  local store="{records: file, hot: memory}"
  [ "$1" = redis ] && store="{records: redis, hot: redis, redis_url: 'redis://127.0.0.1:6390', redis_key_prefix: bench}"
  cat > "$work/$1.yaml" <<CONF
organization: acme
traffic: {listen: 127.0.0.1:$2}
management: {listen: 127.0.0.1:$3, admin_token_env: GW_ADMIN_TOKEN}
data_dir: $work/data-$1
store: $store
environments: [test]
env_groups:
  - {name: default, hostnames: [localhost, 127.0.0.1], environments: [test]}
CONF
  pin 0-1 "$gw" run --config "$work/$1.yaml" > "$work/$1.log" 2>&1 &
  sleep 0.5
  # $! is the subshell running pin(); the gateway is found by its config.
  pids[$1]=$(pgrep -n -f -- "--config $work/$1.yaml")
  for _ in $(seq 50); do api "$3" GET /environments > /dev/null && return; sleep 0.2; done
  echo "gateway $1 did not start" >&2; cat "$work/$1.log" >&2; exit 1
}

stop_all() { # whatever was started, even when a start failed half-way
  pkill -f -- "--config $work/" 2> /dev/null || true
  [ -f "$work/nginx.pid" ] && nginx -c "$work/nginx.conf" -s stop 2> /dev/null
  [ -f "$work/redis.pid" ] && kill "$(cat "$work/redis.pid")" 2> /dev/null
  sleep 1
}

api() { # port method path [json]
  curl -sf -X "$2" -H "Authorization: Bearer $GW_ADMIN_TOKEN" -H 'content-type: application/json' \
    ${4:+-d "$4"} "http://127.0.0.1:$1/v1/organizations/acme$3"
}

provision() { # management-port proxy... ; prints the app's API key
  local port=$1; shift
  local proxies; proxies="$(printf '"%s",' "$@")"
  for proxy in "$@"; do
    "$gw" deploy "$root/benches/$( [ -d "$root/benches/simple/$proxy" ] && echo "simple/$proxy" || echo "$proxy")" \
      --env test --url "http://127.0.0.1:$port" --org acme > /dev/null
  done
  api "$port" POST /apiproducts "{\"name\":\"bench\",\"approvalType\":\"auto\",\"environments\":[\"test\"],\"proxies\":[${proxies%,}],\"apiResources\":[\"/**\"]}" > /dev/null
  api "$port" POST /developers '{"email":"bench@example.com","firstName":"B","lastName":"B","userName":"bench"}' > /dev/null
  api "$port" POST /developers/bench@example.com/apps '{"name":"bench-app","apiProducts":["bench"]}' \
    | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["credentials"][0]["consumerKey"])'
  sleep 1
}

cpu_ticks() { [ "$1" = - ] && echo 0 || awk '{print $14 + $15}' "/proc/$1/stat"; }

load() { # name url pid key rate|max
  local name=$1 url=$2 pid=$3 key=$4 rate=$5 args=(-c 100)
  [ "$rate" != max ] && args=(-c 64 -q "$rate" --latency-correction)
  [ "$key" != - ] && args+=(-H "x-api-key: $key")
  # An unmeasured warm-up before a setup's first run: connections, caches.
  [ "$rate" = "${rates%% *}" ] && pin 2 oha -z 2s --no-tui "${args[@]}" "$url" > /dev/null
  local before; before=$(cpu_ticks "$pid")
  pin 2 oha -z "${secs}s" --no-tui --output-format json "${args[@]}" "$url" > "$out/raw/$name-$rate.json"
  local used=$(( $(cpu_ticks "$pid") - before ))
  local rss=0 hwm=0
  if [ "$pid" != - ]; then
    rss=$(awk '/VmRSS/{print $2}' "/proc/$pid/status"); hwm=$(awk '/VmHWM/{print $2}' "/proc/$pid/status")
  fi
  echo "{\"cpu_ticks\": $used, \"clk_tck\": $(getconf CLK_TCK), \"rss_kb\": $rss, \"hwm_kb\": $hwm}" \
    > "$out/raw/$name-$rate.proc.json"
  echo "$name @ $rate done" >&2
}

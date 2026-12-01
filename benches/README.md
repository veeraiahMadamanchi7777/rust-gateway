# Benchmarks

| Directory | What |
|---|---|
| `simple/` | The first load test (wrk, as fast as it can): pass-through and a policy chain. |
| `fixed-rate/` | Fixed request rates (oha with latency correction): the latency the gateway adds over the backend called directly, maximum throughput, gateway CPU and memory. |
| `keyquota/`, `keyquota-redis/` | Proxies for the fixed-rate runs: VerifyAPIKey then Quota from the API product, counting in memory, or in Redis with `Distributed` and `Synchronous`. |

```sh
cargo install oha                       # plus nginx and redis-server
benches/fixed-rate/run.sh               # 15 s per run at 1000 5000 10000 20000 req/s, then max
benches/fixed-rate/run.sh 30 "500 2000" # other durations and rates
GW=/path/to/rust-gateway OUT=/tmp/x benches/fixed-rate/run.sh   # another build
```

`run.sh` builds the release profile, starts nginx (a fixed 38-byte JSON answer), Redis,
one gateway on file records and memory counters and one entirely on Redis, deploys the
proxies, creates an API product, a developer and an app, and runs oha at each rate and
then unthrottled. `table.py` writes `RESULTS.md` from oha's JSON and the gateway's
`/proc` readings. Added latency is the gateway's percentile minus the backend's at the
same rate.

## Results committed here

`fixed-rate/results/after/` is this branch; `fixed-rate/results/before/` is the
branch's starting point (`8900fbb`) built with the same release profile, run straight
afterwards on the same machine.

**Hardware, and how to read the numbers.** One 4-vCPU cloud container (Intel Xeon
2.30 GHz, no SMT, 16 GB, Linux 6.18), shared with nothing else that we know of but
with no guarantee about its neighbours. The gateway is pinned to cores 0-1 (so its
tokio runtime has two workers), oha to core 2, nginx and Redis together to core 3.
Everything talks over loopback. oha 1.17, nginx 1.24, Redis 7.0. One run per cell.
**Run-to-run variation on this machine is large**: the same binary gave 23.8k and 27.0k
pass-through req/s in two consecutive runs, and the backend alone 117k to 137k. Treat
differences under about 20% between single cells as noise. Nothing here was run
against Apigee or any other gateway.

At the rates the gateway sustains, from `after/RESULTS.md` (ms, added over the backend):

| Setup | Rate | Added p50 | Added p90 | Added p99 | Gateway CPU |
|---|---|---|---|---|---|
| Pass-through | 1000/s | 0.12 | 0.17 | 0.24 | 0.11 cores |
| Pass-through | 10000/s | 0.28 | 0.47 | 0.61 | 0.62 cores |
| Policy chain | 10000/s | 0.43 | 0.72 | 1.92 | 0.85 cores |
| VerifyAPIKey + Quota (memory) | 1000/s | 0.39 | 0.50 | 3.48 | 0.41 cores |
| VerifyAPIKey + Quota (memory) | 5000/s | 1.02 | 1.96 | 3.39 | 1.57 cores |
| VerifyAPIKey + Quota (Redis) | 1000/s | 0.44 | 0.59 | 1.14 | 0.30 cores |

Maximum throughput on two cores: pass-through about 25k req/s, the policy chain 23k,
VerifyAPIKey + Quota 6-7k (memory and Redis alike). Gateway memory stays at 15-24 MB.
Above those rates the queue grows and latency is in seconds (see the full tables).

The API-key setups were limited by VerifyAPIKey reading the key, app, developer and
product from the entity store on every request (four reads; with Redis records, four
round trips), not by Quota. That is now cached; see below.

## The SpikeArrest 429s (before and after)

The policy chain's SpikeArrest is `<Rate>1000000ps</Rate>` with no
`UseEffectiveCount`. Responses other than 200:

| Rate | 1000/s | 5000/s | 10000/s | 20000/s | max |
|---|---|---|---|---|---|
| Before | 12 | 1107 | 4314 | 4856 | 4125 |
| After | 0 | 0 | 0 | 0 | 0 |

Before, the rate was smoothed into one request per microsecond, so requests arriving in
the same microsecond were rejected. The Apigee page says per-second rates are smoothed
"into intervals of milliseconds" with a whole number of requests per interval; the
gateway now uses intervals of at least one millisecond (`spike_arrest.feature`).

## Did this branch make the gateway slower?

Three alternating unthrottled runs of each build (10 s each, req/s):

| Setup | Before | After |
|---|---|---|
| Pass-through | 32251, 28152, 27115 | 27586, 27780, 23292 |
| VerifyAPIKey + Quota (memory) | 7170, 7386, 8751 | 6458, 6172, 6734 |
| VerifyAPIKey + Quota (Redis) | 8691, 6200, 7026 | 5514, 5657, 5294 |

(The policy chain is left out: "before" answered thousands of requests with a cheap
429.) The first measurement after adding metrics showed pass-through CPU at 10k req/s
up from 0.64 to 0.91 cores; the histograms then did 16 contended atomic adds per
observation and every series lookup allocated each label. After making a histogram one
atomic add and a lookup one allocation, pass-through CPU at 10k req/s measured 0.62
cores (before: 0.84 in the same session) and the throughput difference is inside the
noise. A build with switches to turn off the metrics observer and the store-error
wrappers showed no measurable change either way, so they are not what separates the
API-key rows. Redis round trips per request are the same in both builds (six; one more
command runs inside the counter's Lua script). The remaining gap in the Quota rows,
largest with Redis, is not explained; Redis shares a core with nginx in this setup,
which may make it sensitive to the slightly longer script. Worth a profile on a quieter
machine.

## The consumer record cache (`results/cache-before/`, `results/cache-after/`)

VerifyAPIKey (and VerifyAccessToken) now keep the key, app, developer and product they
read in a short-lived in-process cache, dropped on every change (`STATUS.md`).
`cache-before` is `36ab114` (the branch's starting point), `cache-after` the branch with
the cache; same machine, same pinning, same release profile, one full `run.sh` each,
one straight after the other. The same caveats as above apply: one run per cell, and
run-to-run variation near 20%.

| Setup | Max req/s before | Max req/s after |
|---|---|---|
| Pass-through | 22356 | 23219 |
| Policy chain | 18221 | 20472 |
| VerifyAPIKey + Quota (memory) | 6404 | 14505 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 6617 | 10177 |

At fixed rates (added latency over the backend, ms):

| Setup | Rate | Added p50 before / after | Added p99 before / after | CPU before / after |
|---|---|---|---|---|
| VerifyAPIKey + Quota (memory) | 1000/s | 0.39 / 0.16 | 0.96 / 0.35 | 0.39 / 0.16 cores |
| VerifyAPIKey + Quota (memory) | 5000/s | 1.00 / 0.31 | 252.86 / 0.96 | 1.39 / 0.65 cores |
| VerifyAPIKey + Quota (memory) | 10000/s | saturated (6456/s) / 0.79 | - / 2.78 | 1.77 / 1.27 cores |
| VerifyAPIKey + Quota (Redis) | 1000/s | 0.44 / 0.29 | 1.89 / 0.65 | 0.31 / 0.22 cores |
| VerifyAPIKey + Quota (Redis) | 5000/s | 0.97 / 0.58 | 6.61 / 2.92 | 1.37 / 0.92 cores |

The differences are far outside the noise. Key-checked traffic in memory is now about
60% of pass-through (it was about 30%); with Redis the remaining cost is mostly the
Quota counter's round trip on every request (`Distributed` and `Synchronous`).

## The API-key slowdown after the operations branch: parked

Measured with `alternate.sh` (10 alternating rounds per build, 10 s unthrottled each, same
pinning; `8900fbb` against `9e7634e`, both with the release profile; raw results in
`results/alternate-operations/`, A = `8900fbb`, B = `9e7634e`; medians, req/s):

| Setup | 8900fbb | 9e7634e | B / A | Mann-Whitney |
|---|---|---|---|---|
| Pass-through | 27076 | 24139 | 0.89 | every B run below every A run (p < 0.001) |
| VerifyAPIKey + Quota (memory) | 6999 | 6819 | 0.97 | p ≈ 0.05 |
| VerifyAPIKey + Quota (Redis) | 6806 | 6423 | 0.94 | p ≈ 0.03 |

So the difference is real but smaller than the 12-20% recorded above for the API-key
setups, and it shows most clearly on pass-through: about 9 µs more CPU per request (at a
fixed 10000 req/s, `perf stat` task-clock was 67-70 µs per request for `8900fbb` and
65-76 µs for `9e7634e`, overlapping). A profile puts the metrics observer
(`MetricsObserver` → `Flights::tick` on every flow event, 6-8% of the gateway's CPU) at the
top of what is new, but a build with that observer's work removed was only about 1.5% faster
on pass-through (10% and 6% on the API-key setups, which run policy steps), and making
`Flights::tick` cheaper (no string key) changed nothing measurable. **Still unknown:** what
accounts for the rest of the pass-through gap; the engine and listener did not change between
the two commits. Not yet tried: `9e7634e` with no observer and no store wrappers at all (to
tell code from code-layout effects). No fix was made; the work was parked for later.

# Simple load test

Two proxies in front of an nginx backend that returns a small fixed JSON body:

- `pass`: a proxy endpoint, a route rule and a target endpoint, no policies.
- `chain`: SpikeArrest, ExtractVariables on the path, a conditional AssignMessage on
  the request, an AssignMessage on the response, and one conditional flow.

Run it (needs `nginx` and `wrk`):

```sh
benches/simple/run.sh        # 20 seconds per run
benches/simple/run.sh 60     # 60 seconds per run
```

## First result

One 20-second run per row on a 4-core cloud container, with the load tool, nginx and
the gateway sharing the cores. 100 connections, HTTP/1.1 keep-alive, release build,
access log off.

| Run | Requests/sec | p50 | p90 | p99 |
|---|---|---|---|---|
| Backend called directly | 114,466 | 0.87 ms | 1.01 ms | 1.27 ms |
| Gateway, pass-through | 39,341 | 2.49 ms | 3.56 ms | 4.64 ms |
| Gateway, policy chain | 33,135 | 2.97 ms | 4.21 ms | 5.41 ms |

Gateway memory peaked at 25 MB and it used about 2.5 cores.

How to read it:

- wrk sends as fast as it can, so the latency is the gateway at its limit, not the
  latency it adds at a normal request rate. A fixed-rate tool is needed for that.
- The numbers are relative. Everything shared four cores; a dedicated machine with the
  load tool elsewhere will differ.
- About 2.5% of the policy-chain responses were 429 from SpikeArrest. Its rate is set
  to one million per second. Confirmed from the code and fixed: without
  `UseEffectiveCount` the policy smoothed `1000000ps` into one request per
  microsecond, so two requests arriving in the same microsecond collided. The Apigee
  page says per-second rates are smoothed "into intervals of milliseconds" in whole
  requests; the gateway now smooths into intervals of at least one millisecond (1000
  requests per millisecond here) and the 429s are gone. See `../README.md`.
- Nothing here was run against Apigee, Kong or MuleSoft.
  `docs/design/gateway-vs-apigee-example.html` shows these figures beside example
  Apigee values that are placeholders, not measurements.

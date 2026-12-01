## Fixed rate (15 s per run, 64 connections, latency in ms)

| Setup | Rate (req/s) | Achieved | p50 | p90 | p99 | Added p50 | Added p90 | Added p99 | Non-200 | Gateway CPU (cores) | Gateway RSS (MB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Backend called directly | 1000 | 1000 | 0.10 | 0.17 | 0.27 | - | - | - | 0 | - | - |
| Pass-through | 1000 | 1000 | 0.21 | 0.32 | 0.54 | 0.11 | 0.15 | 0.27 | 0 | 0.11 | 16 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 1000 | 1000 | 0.22 | 0.33 | 0.52 | 0.11 | 0.16 | 0.25 | 0 | 0.13 | 23 |
| VerifyAPIKey + Quota (memory) | 1000 | 1000 | 0.49 | 0.69 | 1.23 | 0.39 | 0.52 | 0.96 | 0 | 0.39 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 1000 | 1000 | 0.54 | 0.84 | 2.17 | 0.44 | 0.67 | 1.89 | 0 | 0.31 | 16 |
| Backend called directly | 5000 | 4999 | 0.10 | 0.19 | 0.84 | - | - | - | 0 | - | - |
| Pass-through | 5000 | 4999 | 0.27 | 0.44 | 0.69 | 0.17 | 0.25 | -0.15 | 0 | 0.41 | 16 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 5000 | 5000 | 0.36 | 0.59 | 0.92 | 0.26 | 0.40 | 0.08 | 0 | 0.58 | 23 |
| VerifyAPIKey + Quota (memory) | 5000 | 4999 | 1.10 | 14.61 | 253.70 | 1.00 | 14.42 | 252.86 | 0 | 1.39 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 5000 | 4999 | 1.07 | 1.94 | 7.45 | 0.97 | 1.75 | 6.61 | 0 | 1.37 | 17 |
| Backend called directly | 10000 | 9998 | 0.09 | 0.19 | 0.53 | - | - | - | 0 | - | - |
| Pass-through | 10000 | 10000 | 0.46 | 0.77 | 1.26 | 0.37 | 0.58 | 0.72 | 0 | 0.78 | 17 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 10000 | 9999 | 0.65 | 1.08 | 2.28 | 0.56 | 0.89 | 1.74 | 0 | 1.01 | 22 |
| VerifyAPIKey + Quota (memory) | 10000 | 6456 | 2642.97 | 4769.10 | 5269.00 | 2642.88 | 4768.91 | 5268.47 | 0 | 1.77 | 24 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 10000 | 6205 | 3171.44 | 5075.09 | 5629.19 | 3171.34 | 5074.90 | 5628.65 | 0 | 1.61 | 19 |
| Backend called directly | 20000 | 19997 | 0.11 | 0.30 | 0.79 | - | - | - | 0 | - | - |
| Pass-through | 20000 | 19996 | 1.08 | 3.33 | 9.15 | 0.96 | 3.03 | 8.36 | 0 | 1.42 | 19 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 20000 | 17000 | 1149.86 | 1997.20 | 2219.11 | 1149.74 | 1996.90 | 2218.32 | 0 | 1.72 | 22 |
| VerifyAPIKey + Quota (memory) | 20000 | 6680 | 5130.36 | 9028.57 | 9905.29 | 5130.25 | 9028.27 | 9904.50 | 0 | 1.77 | 24 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 20000 | 5972 | 5271.44 | 9523.18 | 10419.43 | 5271.33 | 9522.87 | 10418.65 | 0 | 1.64 | 19 |

## Maximum throughput (15 s per run, 100 connections)

| Setup | Max req/s | p50 | p99 | Non-200 | Gateway CPU (cores) | Gateway peak RSS (MB) |
|---|---|---|---|---|---|---|
| Backend called directly | 127649 | 0.20 | 12.28 | 0 | - | - |
| Pass-through | 22356 | 4.39 | 8.76 | 0 | 1.66 | 22 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 18221 | 5.43 | 9.44 | 0 | 1.75 | 23 |
| VerifyAPIKey + Quota (memory) | 6404 | 15.67 | 25.38 | 0 | 1.77 | 25 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 6617 | 14.93 | 20.40 | 0 | 1.64 | 21 |

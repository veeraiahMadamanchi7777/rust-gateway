## Fixed rate (15 s per run, 64 connections, latency in ms)

| Setup | Rate (req/s) | Achieved | p50 | p90 | p99 | Added p50 | Added p90 | Added p99 | Non-200 | Gateway CPU (cores) | Gateway RSS (MB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Backend called directly | 1000 | 1000 | 0.10 | 0.17 | 0.29 | - | - | - | 0 | - | - |
| Pass-through | 1000 | 1000 | 0.22 | 0.36 | 1.03 | 0.13 | 0.20 | 0.74 | 0 | 0.12 | 17 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 1000 | 1000 | 0.21 | 0.32 | 0.59 | 0.11 | 0.15 | 0.30 | 0 | 0.12 | 23 |
| VerifyAPIKey + Quota (memory) | 1000 | 1000 | 0.26 | 0.40 | 0.64 | 0.16 | 0.23 | 0.35 | 0 | 0.16 | 25 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 1000 | 1000 | 0.39 | 0.57 | 0.93 | 0.29 | 0.40 | 0.65 | 0 | 0.22 | 18 |
| Backend called directly | 5000 | 4999 | 0.10 | 0.17 | 0.34 | - | - | - | 0 | - | - |
| Pass-through | 5000 | 4999 | 0.28 | 0.46 | 0.90 | 0.19 | 0.28 | 0.56 | 0 | 0.43 | 18 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 5000 | 5000 | 0.34 | 0.55 | 1.19 | 0.24 | 0.38 | 0.85 | 0 | 0.54 | 23 |
| VerifyAPIKey + Quota (memory) | 5000 | 4999 | 0.41 | 0.69 | 1.29 | 0.31 | 0.51 | 0.96 | 0 | 0.65 | 25 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 5000 | 4999 | 0.67 | 1.11 | 3.26 | 0.58 | 0.93 | 2.92 | 0 | 0.92 | 19 |
| Backend called directly | 10000 | 9998 | 0.10 | 0.21 | 0.51 | - | - | - | 0 | - | - |
| Pass-through | 10000 | 9998 | 0.46 | 0.80 | 2.11 | 0.35 | 0.59 | 1.59 | 0 | 0.76 | 19 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 10000 | 9998 | 0.59 | 0.98 | 1.60 | 0.48 | 0.77 | 1.08 | 0 | 0.96 | 23 |
| VerifyAPIKey + Quota (memory) | 10000 | 9998 | 0.90 | 1.47 | 3.29 | 0.79 | 1.26 | 2.78 | 0 | 1.27 | 25 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 10000 | 9865 | 57.67 | 147.58 | 182.12 | 57.57 | 147.37 | 181.61 | 0 | 1.68 | 20 |
| Backend called directly | 20000 | 19997 | 0.10 | 0.25 | 0.60 | - | - | - | 0 | - | - |
| Pass-through | 20000 | 19998 | 1.09 | 2.63 | 7.80 | 0.99 | 2.37 | 7.20 | 0 | 1.48 | 21 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 20000 | 19882 | 37.79 | 91.14 | 103.07 | 37.69 | 90.89 | 102.47 | 0 | 1.76 | 24 |
| VerifyAPIKey + Quota (memory) | 20000 | 13820 | 2247.18 | 4135.89 | 4590.62 | 2247.08 | 4135.64 | 4590.01 | 0 | 1.76 | 25 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 20000 | 10310 | 3900.45 | 6651.82 | 7195.69 | 3900.35 | 6651.57 | 7195.09 | 0 | 1.71 | 20 |

## Maximum throughput (15 s per run, 100 connections)

| Setup | Max req/s | p50 | p99 | Non-200 | Gateway CPU (cores) | Gateway peak RSS (MB) |
|---|---|---|---|---|---|---|
| Backend called directly | 125936 | 0.20 | 12.30 | 0 | - | - |
| Pass-through | 23219 | 4.29 | 7.26 | 0 | 1.76 | 24 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 20472 | 4.87 | 8.12 | 0 | 1.80 | 25 |
| VerifyAPIKey + Quota (memory) | 14505 | 6.85 | 11.61 | 0 | 1.77 | 25 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 10177 | 9.77 | 14.43 | 0 | 1.71 | 24 |

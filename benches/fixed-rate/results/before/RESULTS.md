## Fixed rate (15 s per run, 64 connections, latency in ms)

| Setup | Rate (req/s) | Achieved | p50 | p90 | p99 | Added p50 | Added p90 | Added p99 | Non-200 | Gateway CPU (cores) | Gateway RSS (MB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Backend called directly | 1000 | 1000 | 0.09 | 0.15 | 0.25 | - | - | - | 0 | - | - |
| Pass-through | 1000 | 1000 | 0.20 | 0.30 | 0.52 | 0.11 | 0.15 | 0.27 | 0 | 0.10 | 16 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 1000 | 1000 | 0.21 | 0.31 | 0.50 | 0.12 | 0.16 | 0.25 | 12 | 0.12 | 22 |
| VerifyAPIKey + Quota (memory) | 1000 | 1000 | 0.40 | 0.50 | 0.75 | 0.31 | 0.35 | 0.50 | 0 | 0.30 | 22 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 1000 | 1000 | 0.58 | 0.84 | 1.30 | 0.49 | 0.69 | 1.05 | 0 | 0.32 | 15 |
| Backend called directly | 5000 | 4999 | 0.07 | 0.14 | 0.68 | - | - | - | 0 | - | - |
| Pass-through | 5000 | 4999 | 0.22 | 0.36 | 0.57 | 0.15 | 0.22 | -0.11 | 0 | 0.34 | 16 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 5000 | 4999 | 0.32 | 0.54 | 0.80 | 0.25 | 0.39 | 0.12 | 1107 | 0.51 | 22 |
| VerifyAPIKey + Quota (memory) | 5000 | 4999 | 0.96 | 1.79 | 5.22 | 0.88 | 1.64 | 4.54 | 0 | 1.34 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 5000 | 4999 | 1.03 | 1.57 | 3.32 | 0.95 | 1.43 | 2.64 | 0 | 1.31 | 16 |
| Backend called directly | 10000 | 9999 | 0.09 | 0.17 | 0.36 | - | - | - | 0 | - | - |
| Pass-through | 10000 | 9998 | 0.49 | 0.84 | 5.01 | 0.41 | 0.67 | 4.65 | 0 | 0.84 | 18 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 10000 | 9999 | 0.52 | 0.90 | 1.49 | 0.43 | 0.73 | 1.13 | 4314 | 0.86 | 22 |
| VerifyAPIKey + Quota (memory) | 10000 | 6306 | 2289.22 | 4825.45 | 5476.94 | 2289.13 | 4825.28 | 5476.58 | 0 | 1.77 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 10000 | 7215 | 2347.37 | 3950.18 | 4157.10 | 2347.29 | 3950.01 | 4156.74 | 0 | 1.61 | 18 |
| Backend called directly | 20000 | 19996 | 0.10 | 0.26 | 0.59 | - | - | - | 0 | - | - |
| Pass-through | 20000 | 19997 | 1.08 | 4.30 | 17.99 | 0.98 | 4.04 | 17.40 | 0 | 1.47 | 19 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 20000 | 19904 | 112.97 | 245.89 | 288.93 | 112.86 | 245.63 | 288.34 | 4856 | 1.71 | 22 |
| VerifyAPIKey + Quota (memory) | 20000 | 7904 | 4883.85 | 8158.58 | 8990.88 | 4883.75 | 8158.32 | 8990.29 | 0 | 1.77 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 20000 | 7207 | 4852.99 | 8884.95 | 9538.90 | 4852.89 | 8884.69 | 9538.31 | 0 | 1.62 | 18 |

## Maximum throughput (15 s per run, 100 connections)

| Setup | Max req/s | p50 | p99 | Non-200 | Gateway CPU (cores) | Gateway peak RSS (MB) |
|---|---|---|---|---|---|---|
| Backend called directly | 110730 | 0.22 | 12.35 | 0 | - | - |
| Pass-through | 26964 | 3.68 | 6.36 | 0 | 1.75 | 22 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 20685 | 4.82 | 8.18 | 4125 | 1.77 | 22 |
| VerifyAPIKey + Quota (memory) | 6936 | 14.16 | 25.90 | 0 | 1.77 | 24 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 7325 | 13.32 | 22.14 | 0 | 1.62 | 20 |

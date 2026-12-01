## Fixed rate (15 s per run, 64 connections, latency in ms)

| Setup | Rate (req/s) | Achieved | p50 | p90 | p99 | Added p50 | Added p90 | Added p99 | Non-200 | Gateway CPU (cores) | Gateway RSS (MB) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Backend called directly | 1000 | 1000 | 0.09 | 0.16 | 0.28 | - | - | - | 0 | - | - |
| Pass-through | 1000 | 1000 | 0.21 | 0.32 | 0.52 | 0.12 | 0.17 | 0.24 | 0 | 0.11 | 16 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 1000 | 1000 | 0.24 | 0.36 | 0.62 | 0.15 | 0.20 | 0.35 | 0 | 0.14 | 22 |
| VerifyAPIKey + Quota (memory) | 1000 | 1000 | 0.48 | 0.66 | 3.76 | 0.39 | 0.50 | 3.48 | 0 | 0.41 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 1000 | 1000 | 0.53 | 0.75 | 1.42 | 0.44 | 0.59 | 1.14 | 0 | 0.30 | 15 |
| Backend called directly | 5000 | 5000 | 0.08 | 0.13 | 0.22 | - | - | - | 0 | - | - |
| Pass-through | 5000 | 5000 | 0.28 | 0.46 | 0.71 | 0.21 | 0.33 | 0.49 | 0 | 0.43 | 16 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 5000 | 4999 | 0.34 | 0.55 | 0.81 | 0.27 | 0.42 | 0.58 | 0 | 0.54 | 22 |
| VerifyAPIKey + Quota (memory) | 5000 | 4999 | 1.09 | 2.09 | 3.61 | 1.02 | 1.96 | 3.39 | 0 | 1.57 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 5000 | 4918 | 1.90 | 181.13 | 267.67 | 1.82 | 181.00 | 267.44 | 0 | 1.58 | 18 |
| Backend called directly | 10000 | 9999 | 0.08 | 0.14 | 0.29 | - | - | - | 0 | - | - |
| Pass-through | 10000 | 9998 | 0.35 | 0.61 | 0.90 | 0.28 | 0.47 | 0.61 | 0 | 0.62 | 17 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 10000 | 9999 | 0.50 | 0.85 | 2.21 | 0.43 | 0.72 | 1.92 | 0 | 0.85 | 22 |
| VerifyAPIKey + Quota (memory) | 10000 | 5844 | 3006.24 | 5626.22 | 6166.61 | 3006.16 | 5626.08 | 6166.32 | 0 | 1.76 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 10000 | 5762 | 2905.89 | 5625.42 | 6291.63 | 2905.82 | 5625.29 | 6291.34 | 0 | 1.63 | 18 |
| Backend called directly | 20000 | 19998 | 0.11 | 0.29 | 0.58 | - | - | - | 0 | - | - |
| Pass-through | 20000 | 19653 | 1.23 | 176.76 | 261.75 | 1.12 | 176.47 | 261.17 | 0 | 1.50 | 20 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 20000 | 19610 | 20.74 | 105.03 | 263.76 | 20.63 | 104.74 | 263.18 | 0 | 1.71 | 22 |
| VerifyAPIKey + Quota (memory) | 20000 | 5613 | 5284.14 | 9689.50 | 10685.42 | 5284.02 | 9689.21 | 10684.84 | 0 | 1.77 | 23 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 20000 | 5052 | 5674.89 | 10187.14 | 11102.90 | 5674.78 | 10186.85 | 11102.31 | 0 | 1.63 | 18 |

## Maximum throughput (15 s per run, 100 connections)

| Setup | Max req/s | p50 | p99 | Non-200 | Gateway CPU (cores) | Gateway peak RSS (MB) |
|---|---|---|---|---|---|---|
| Backend called directly | 117146 | 0.21 | 12.31 | 0 | - | - |
| Pass-through | 24889 | 3.94 | 7.17 | 0 | 1.77 | 22 |
| Policy chain (SpikeArrest, ExtractVariables, 2x AssignMessage) | 23110 | 4.22 | 8.06 | 0 | 1.81 | 22 |
| VerifyAPIKey + Quota (memory) | 6583 | 15.08 | 26.20 | 0 | 1.78 | 24 |
| VerifyAPIKey + Quota (Redis, Distributed + Synchronous) | 6125 | 16.08 | 23.21 | 0 | 1.63 | 20 |

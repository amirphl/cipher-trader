# Performance objectives, capacity model, and durability budgets

## Objective hierarchy

Tier 0 correctness and Tier 1 safety outrank throughput. Every optimization records its deployment profile, hardware, compiler, workload, semantic fingerprint, and disable switch. Example rates in earlier reports are illustrative until a reviewed baseline is committed.

## Required service-level objectives

Before promoting an optimized path, publish numeric targets and measured results for each supported profile on named reference hardware:

| Area | Required measurements |
| --- | --- |
| Feed ingest | sustained/burst updates and bytes per second, decode/normalize cost, lag, loss/gap count |
| Session dispatch | source-to-callback and callback duration p50/p95/p99/p99.9/p99.99, queue delay, jitter |
| Execution | intent-to-risk, risk-to-send, submit/ack/fill latency, cancel/replace latency, rejection rate |
| Memory | allocations and bytes/event after warmup, page faults, RSS, memory per book/order/instrument/session |
| Order books | updates/s by depth and payload, recovery time, buffered deltas, cache misses |
| Research | events/bars/bytes/s, trial/s, speedup and efficiency by worker count, cache hit ratio |
| Storage | journal append/group-commit/fsync, snapshot time/size, scan/query throughput, compaction overhead |
| Recovery | journal replay and reconciliation duration, recovery-point exposure, catch-up time under live input |
| API/UI | bounded fan-out latency, slow-client behavior, query time, memory/CPU isolation from trading |

Capacity targets also state maximum instruments, books/depth, strategies, accounts, open orders, sessions, workers, subscriptions, and retained data. Saturation tests measure behavior above capacity, not only the happy path.

## Baseline governance

Phase 1 establishes reference machines and numeric budgets in the benchmark evidence store before low-level optimization. Each result records CPU model/topology, NUMA, memory, kernel/OS, NIC where relevant, compiler/build flags, dependency versions, dataset, model/profile, dispatch path, and correctness digest. Noise envelopes and regression thresholds are workload-specific.

Zero unresolved critical-event loss, balanced exact accounting, deterministic canonical output, and safe overload behavior are invariant gates. Low-latency profiles target zero post-warmup allocations on the measured steady-state hot path; any exception names its allocation site and bounded frequency.

## Durability paths

The general prohibition on filesystem work in the low-latency hot path has one explicit exception: **strict mode cannot transmit an order intent before its required journal durability acknowledgment**. Strict mode therefore includes journal append/flush coordination in its order-intent latency SLO. It can use batching/group commit only when every included intent is recoverable at the acknowledged boundary and ordering remains deterministic.

Low-latency mode transmits before asynchronous durability, records the durability gap, meters its maximum exposure, and mandates reconciliation after restart. This is a separate typed profile with its own SLOs and risk acceptance; it cannot be enabled incidentally by queue overload.

Journal backpressure never converts strict mode into low-latency mode. If durable capacity is exhausted, strict mode blocks new transmission and activates health/risk policy. Execution/account ingress remains lossless and recoverable.

## Performance tiers and reporting

Benchmarks separate decode, book mutation, feature update, callback, allocation/netting, risk, OMS, ledger, durability, and reporting. Reports include tail latency under concurrent disk/network/UI load and under recovery, not only idle averages. Performance promotion requires correctness first, statistically stable comparisons second, and operational evidence under realistic interference third.

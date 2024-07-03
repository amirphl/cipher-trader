# Performance tiers and deployment profiles plan

## Engineering tiers

Tier 0 accounting and state transitions optimize correctness; Tier 1 live market data, OMS and risk optimize deterministic latency; Tier 2 replay, features and indicators optimize throughput; Tier 3 APIs and persistence optimize maintainability; Tier 4 reports and charts optimize development productivity. Optimization work must state its tier and cannot weaken a higher-priority correctness contract.

## Deployment profiles

Research enables batch/vector execution, many quota-managed workers and larger caches. Standard live prioritizes reliability, complete observability and conservative resource use. Low-latency live may enable CPU pinning, preallocation, reduced asynchronous telemetry, kernel tuning and NIC timestamping. Profiles are typed configuration overlays with provenance, not compile-time forks or scattered conditionals.

## Hot and research paths

The Tier 1 session path targets no database queries, cache calls, JSON encoding or blocking locks, and an allocation budget approaching zero after warmup. Filesystem work is excluded from the low-latency asynchronous-durability path; strict durability explicitly includes the required journal durability acknowledgment before transmission and publishes its own latency budget. Durable journaling and telemetry use bounded asynchronous channels with loss policies matching event criticality. Research reads immutable Parquet through Arrow/memory mapping, reuses versioned feature caches, distributes trials through locality-aware workers and streams metrics to the experiment store.

## Acceptance

Each profile publishes latency/throughput, allocation, memory and recovery budgets. CI compares architecture-aware benchmarks by CPU class; regressions beyond the approved envelope fail or require recorded review. Scalar reference paths remain available for correctness and portability.

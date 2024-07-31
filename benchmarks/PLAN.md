# Benchmark package plan

## Harness and evidence

Google Benchmark covers microkernels; an application harness covers end-to-end sessions, capacity, interference and memory. Establish baselines before optimization and preserve exact/analytical correctness fingerprints in every run. Numeric objectives follow `architecture/performance-objectives.md` and are recorded by profile and named reference hardware.

Every result includes build/compiler/flags, dependency and model versions, OS/kernel, CPU/topology/NUMA, memory, NIC where applicable, dataset and calibration, durability/execution profile, CPU dispatch, worker/shard count, warmup/repetitions, raw samples and statistical noise. A speed result without its correctness fingerprint is invalid.

## Core workloads

- One symbol/five years of one-minute bars and 100 sparse instruments.
- Watermark-heavy idle/skewed/heartbeat sources and equal-time multi-instrument bursts.
- High-frequency L1/L2/L3 updates by depth, snapshot/gap rebuild and large option chains.
- One million order transitions, amend/cancel/fill races, dedup and reconciliation.
- Ten million indicator/feature samples, batch/stream/SIMD and graph-cache variants.
- Target optimization, rebalancing, cross-strategy netting, virtual-fill attribution and shared reservations.
- TWAP/VWAP/participation/shortfall scheduling, market making and smart routing at high child-order rates.
- Portfolio covariance/VaR/expected shortfall, full derivative revaluation and large stress/Monte Carlo matrices.
- Journal strict append/group commit/fsync and low-latency asynchronous paths, snapshots and replay.
- Parquet ingest, compaction, manifest/pruning, DuckDB scans and hot/cold restore.
- API/WebSocket fan-out, frontend-sized query windows and slow clients under trading load.
- Local/remote workers, cache cold/warm, data-locality transfers and 100 parallel backtests/optimization trials.

## Required measurements

Measure events/bars/bytes per second, trials/s, wall/CPU time, speedup/efficiency, peak/steady memory, allocations and bytes/event, page faults, cache/TLB misses, context switches, queue high water/lag, startup, storage write amplification/compaction debt and network transfer. Report p50/p95/p99/p99.9/p99.99 callback, dispatch, allocation/netting/risk, submit/ack/cancel and recovery timings where applicable.

Capacity runs vary instruments/books/depth, strategies, accounts, open orders, sessions, workers, subscriptions and retained data. Overload runs measure backpressure, gap/recovery and catch-up. Recovery runs measure journal/snapshot replay, venue reconciliation, failover and RTO/RPO.

## Interference and deployment profiles

Repeat critical live benchmarks with concurrent journaling, compaction, API/UI fan-out, tracing, research workers, clock stress and network bursts. Compare standard live, strict durability, low-latency and optional colocated profiles. Evaluate LTO/PGO/post-link tools, huge pages, CPU/IRQ/NUMA placement, allocators and kernel-bypass only through measured opt-in experiments.

CI compares statistically stable baselines by hardware class. A material regression outside the workload-specific envelope fails or requires an owner-approved expiring waiver. Performance changes cannot alter canonical outputs, quality checks, durability or loss policy.

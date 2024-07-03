# Low-latency and colocated deployment plan

## Scope

The standard live profile remains portable and reliability-first. This optional profile addresses measured microsecond-sensitive and colocated deployments. Each feature requires a workload benchmark, host capability check, rollback, and operational runbook.

## Host and CPU controls

Document isolated/dedicated CPUs, cpuset/cgroup placement, IRQ and network-queue affinity, NUMA-local memory, page-cache interaction, transparent/static huge-page evaluation, frequency/governor and power-state behavior, and thermal stability. Measure cache-line contention, false sharing, TLB/page faults, context switches, and cross-NUMA traffic before changing layouts.

Build evaluation includes LTO, profile-guided optimization, compiler-specific vectorization reports, and post-link optimization where reproducible. Deterministic reference artifacts remain available and optimized builds rerun correctness fingerprints.

## Networking and time

A colocated profile records exchange cross-connect/feed handler topology, binary/multicast feed and order protocols, switch/NIC capabilities, socket buffers, busy polling where measured, interrupt moderation, packet loss, and hardware timestamp validation. PTP design includes grandmaster/boundary-clock quality, offset/uncertainty monitoring, holdover, and failure behavior.

Kernel-bypass or user-space networking candidates such as DPDK, AF_XDP, or vendor stacks require separate security, compatibility, CPU-cost, and benchmark review. They remain adapter/deployment options behind existing transport/protocol boundaries. Capture/replay must still see equivalent source facts.

## Process and durability

Pin the authoritative writer and I/O workers only after measuring benefit and contention. Preallocate bounded queues/books/order pools and separate hot/cold fields. Avoid blocking logging, allocation, locks, and unrelated process work. Strict journaling retains its defined durability semantics and has a dedicated measured storage path; overload cannot silently switch durability modes.

## End-to-end measurement

Measure wire/feed receive to normalized event, book/feature update, callback, allocation/netting/risk, OMS, gateway encode/send, and NIC transmit where hardware supports it. Report p50/p95/p99/p99.9/p99.99, jitter, outliers, dropped/gapped packets, queue depth, and thermal/load duration. Short idle microbenchmarks are insufficient.

## Promotion and safety

Validate a standard portable fallback, unsupported-host detection, no illegal CPU instructions, calibrated clock health, soak under market bursts, kill-switch independence, and complete recovery. Deployment changes never relax sequence checks, risk, accounting, journaling, or venue reconciliation.

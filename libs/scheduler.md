# `scheduler` library plan

## Responsibility

Own topology-aware scheduling and quotas for sessions and research tasks. It coordinates available CPU, memory and optional NUMA/GPU capabilities without embedding research semantics or relying on unbounded global thread pools. `scheduler/distributed-and-data-locality` extends the same leased worker protocol to remote workers, content-addressed artifact caches, data-locality decisions, preemptible capacity and topology-independent deterministic outcomes.

## Policy

Parallelism layers are explicit: experiments, trials, symbols and vector kernels. A resource plan prevents nested oversubscription and records affinity/NUMA decisions. Standard profiles remain portable; pinning and NUMA placement are optional measured optimizations, potentially using oneTBB behind a private adapter.

## Verification

Tests cover fair admission, cancellation, quotas, topology changes and deterministic results across worker counts. Benchmarks measure utilization and interference. Completion requires every job to declare resource needs and every scheduler decision to be observable.

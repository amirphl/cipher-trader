# Order-book analytics and replay submodule plan

Compute incremental spread, midpoint, depth, imbalance and related metrics from immutable book views. Metrics state their required fidelity and do not silently substitute unavailable data.

Replay consumes snapshots/deltas in canonical order and can checkpoint compact book state. Batch acceleration must reproduce the same checkpoints and metrics. Benchmarks separate decoding, mutation, view publication and analytics costs.

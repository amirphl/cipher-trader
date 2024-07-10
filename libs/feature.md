# `feature` library plan

## Responsibility

Own the typed feature computation graph shared by strategies, ML datasets, reports and research queries. It plans dependency deduplication, incremental/batch kernels, state checkpointing and versioned caching; indicators are feature providers, not a separate graph runtime.

## Graph contract

Nodes declare typed inputs/outputs, parameters, lookback, update semantics, determinism, numerical mode and implementation version. Graph compilation detects cycles, deduplicates equivalent nodes and schedules stateful/stateless operations without leaking future data. A cache key includes dataset version, graph/node hash, reference-data version, execution mode and relevant numerical policy.

## Verification

Batch, streaming, restart and accelerated paths must match declared tolerances. Tests cover graph hashing, parameter identity, missing data, multi-instrument alignment, cache invalidation and temporal leakage. Completion requires one computed feature to be reusable across all consumers without recomputation or semantic drift.

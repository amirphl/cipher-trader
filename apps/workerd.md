# `workerd` application plan

## Responsibility and boundary

`workerd` is the optional isolated execution host for backtests, Monte Carlo trials, optimization trials, feature calculation and metric calculation. It consumes versioned worker commands, immutable artifact references and quotas; it does not own scheduling policy, mutate coordinator databases directly or define research semantics.

## Lifecycle and safety

On startup it negotiates protocol/capabilities, validates checksums and configuration, reserves resources, executes one leased unit, emits progress/heartbeats/checkpoints and commits an idempotent terminal result. Cancellation, timeout, crash and orphan recovery are explicit. Large inputs/outputs use Arrow IPC or Parquet; control messages use the selected protocol encoding.

## Verification and completion

Test every command, version mismatch, quota violation, duplicate lease, crash boundary, cancellation and checksum failure. Local-process and future remote workers must return topology-independent deterministic results. Completion requires sandbox/isolation guidance and no direct dependency from domain libraries on the executable.

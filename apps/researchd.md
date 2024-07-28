# `researchd` application plan

## Scope

Coordinate canonical/accelerated backtests, benchmarks, optimization, Monte Carlo, statistical/scenario validation, generic transformations/features, alternative-data queries and ML/model-governance workflows. It owns job state and local/distributed worker supervision, not trading semantics, datasets or experiment meaning.

## Job model

Jobs have immutable submitted configuration, dataset and strategy digests, resource limits, priority, lifecycle state, progress, cancellation token, checkpoints where supported, result references, logs, and failure details. Draft, queued, running, cancel-requested, stopped, completed, failed, and orphan-reconciled transitions are validated.

Each trial/scenario/backtest executes in `workerd` isolation by default. Workers receive a versioned command, open checksum-verified immutable datasets, instantiate the selected semantics-compatible engine, emit bounded progress/heartbeats/checkpoints and return idempotent result/experiment manifests. The coordinator reclaims processes and memory after every unit of work.

## Scheduling

Use `scheduler` to enforce CPU, memory, disk, time, file and job quotas with fair concurrency, explicit parallel layers and optional data-locality-aware remote placement. Dataset/artifact pages may be shared read-only through content-addressed caches. Addressable random keys derive from stable experiment/trial/sample identity, independent of scheduling. Cancellation is cooperative first and forced after a deadline, with leases/status persisted before launch to avoid orphan ambiguity.

## Integration

Use research, worker, scheduler, dataset, experiment, storage, API and observability ports. Optuna, sklearn and MCP stay in separate sidecars. PostgreSQL stores job metadata; Parquet/object files store large results; Arrow IPC serves appropriate worker-local bulk exchange and no result blob is forced through the database.

## Verification

Test validation failures, start races, orphan recovery, cancel/terminate/resume, worker crash, resource exhaustion, partial output cleanup, deterministic reruns, run-order isolation, and parallel parity. Completion includes dashboard/API and CLI workflows equivalent to Jesse research sessions.

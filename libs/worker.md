# `worker` library plan

## Responsibility

Own versioned research work protocol and worker lifecycle shared by `researchd` and `workerd`. Commands include `RunBacktest`, `RunMonteCarlo`, `RunPortfolioScenario`, `RunOptimizationTrial`, `CalculateFeatures`, `ValidateAlternativeData`, `CalculateMetrics`, `CalculateTCA` and `EvaluateModel`.

## Contract

Requests reference immutable manifests/artifacts and resource limits. Responses include acceptance, progress, heartbeat, checkpoint, terminal result or typed failure. Delivery may be at-least-once, so leases and outcomes are idempotent. Control encoding is replaceable; bulk data travels via Arrow IPC or Parquet.

## Verification

Run protocol version, duplication, reordering, cancellation, crash/orphan and checksum suites against in-process, local-process and future remote transports. Execution topology must not affect deterministic results. Coordinator and worker never share mutable domain state.

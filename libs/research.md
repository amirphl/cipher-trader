# `research` library plan

## Responsibility

Own mode-neutral research use cases and composition: backtest construction, benchmark matrices, portfolio/execution/scenario experiments, bitemporal alternative-data workflows, rule-significance and ML/model-governance integration. Dedicated `portfolio_construction`, `optimization`, `monte_carlo`, `statistics`, `feature`, `dataset`, `alternative_data`, `experiment`, `model_governance` and `worker` libraries own their reusable semantics.

## Architecture

Research chooses the canonical engine for reference semantics or accelerated engine for parity-certified workloads over immutable datasets, simulated clock/execution and a reproducibility manifest. It does not fork trading meaning. Long jobs are coordinator-managed and process-isolated; this library emits versioned worker commands rather than owning transport/process state.

## Workflows

- Backtest validates routes/scopes, data/warmup, availability/revision policy, calendars, allocation/netting, execution algorithms, actual/scenario risk and model config.
- Benchmark expands strategies/instruments/timeframes/configs, portfolio/execution policies and calibration versions and stores comparable results.
- Optimization defines heterogeneous parameters, trials, objectives, train/test validation, and resume. Portfolio-construction optimizers remain a separate domain service invoked by backtests.
- Monte Carlo supports trade-order resampling, synthetic candle paths and portfolio scenario paths with confidence summaries.
- Significance tests align entry rules, bootstrap random entries, calculate effect/p-values, and produce plots/data.
- ML records leakage-safe features/labels, exports datasets, validates ONNX artifacts, serves inference ports and links signed model-governance promotion/monitoring evidence.
- Alternative-data workflows issue bitemporal availability/revision-safe queries and transformations.

## Dependencies

Use engine/simulation/analytics/dataset/experiment/worker ports and native feature kernels. Scheduling/resource policy belongs to `scheduler`. Optuna and sklearn live behind sidecars; the Python SDK and Arrow exchange belong to `interop`. Ray, joblib, pandas and embedded Python are removed from native execution.

## Verification

Cover Jesse public research API, isolated state/reset, run-order independence, cancellations/failures, seeded pipelines, confidence intervals, optimization isolation, session persistence, and plots/reports. Results always store complete reproducibility descriptors.

# Backtest and benchmark submodule plan

Construct deterministic sessions from configuration, strategy packages, catalog snapshot, historical/alternative datasets, simulated clock/venue, portfolio allocation/netting and execution algorithms, actual/scenario risk, model/routing/calibration artifacts and output selection. Validate ranges, warmup, availability/revision policy, subscriptions, common safe start, data quality, calendars and model requirements before running.

One canonical event replay handles dense and sparse timelines. Accelerated paths are opt-in after differential proof. Isolated backtests copy or read immutable inputs and clean all state on success/failure. Benchmark expands a versioned matrix of strategies, instruments, timeframes, periods, models, and seeds with comparable result descriptors.

Port Jesse research/backtest and backtest mode including generated bars, pipelines, cancellation, progress, charts/reports, and fast/full modes. Golden tests cover one/multi-route, gaps, opening gaps, real strategies, run-order independence, unchanged input data, and exact result fingerprints.

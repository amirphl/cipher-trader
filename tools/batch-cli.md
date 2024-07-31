# Batch CLI contract plan

Plan noninteractive, reproducible command contracts for data import/validation/query, backtest, optimization, Monte Carlo, feature calculation, replay, benchmark, configuration validation and diagnostics. Commands accept typed config/manifests, never depend on the GUI and report deterministic exit categories.

Machine output schemas are independently versioned. JSON and MessagePack serve control/results; Parquet serves tabular outputs. Human progress goes to a separate stream so pipelines remain parseable. Golden tests cover stable field names, cancellation, partial failure, redaction and backward-compatible aliases.

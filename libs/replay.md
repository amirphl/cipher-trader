# `replay` library plan

## Responsibility

Own exact session replay and record/replay debugging over versioned journals. Unlike a market-only backtest, replay can inject market data, account updates, acknowledgements, fills, timers, strategy events and lifecycle facts in original total order.

## Modes and boundary

Exact replay uses the canonical engine, recorded timing/ordering metadata and compatible strategy state snapshots. Diagnostic replay supports pause, step, seek-to-snapshot and state/event inspection without mutating the source journal. Research acceleration is separately labeled and cannot claim exact reproduction.

## Verification

Recorded production-like sessions must reproduce canonical state, intents, ledgers and failure at the same journal boundary. Tests cover old schemas, missing segments, corrupt tails, strategy version mismatch and privacy-safe export. Completion enables a stable batch CLI session replay with a machine-readable comparison report.

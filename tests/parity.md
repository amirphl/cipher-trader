# Behavioral parity test package plan

Pin the exact Jesse commit, Python/Rust/dependency versions, configuration, strategy, candles, fee/margin assumptions, and random seeds. Run equivalent Python and Rust cases and compare canonical orders, timestamps, fills, positions, ledger-derived balances, fees, PnL, liquidations, closed trades, metrics, bars, annotations, and indicators.

Initial golden corpus is extracted from Jesse tests for partial fills, smart market/limit/stop selection, protective conflicts, cancellation, reduce-only, long/short spot/futures cross/isolated, insufficient margin, liquidation, opening gaps, sparse/multi-instrument replay, warmup/data routes, forming/generated bars, strategy hooks/properties, charts, metrics, research sessions, and real-strategy fingerprints.

Every mismatch is classified as implementation defect, fixture defect, corrected legacy behavior, legacy-only adapter behavior, or accepted numerical tolerance. Corrected behavior needs an ADR and dual expected result. The parity runner stores full reproducibility and diff artifacts and cannot bless outputs automatically in release CI.

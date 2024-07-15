# `orderbook` library plan

## Responsibility

Own L1/L2/L3 book state, snapshot-plus-delta reconstruction, sequence validation, queue/level views, depth/imbalance metrics and deterministic replay. Market data owns normalized facts; microstructure consumes book views; neither reimplements reconstruction.

## Architecture

Use cache-conscious flat price-level structures, dense side-local indexing where appropriate and explicit bounded memory. A book instance is single-writer and publishes immutable views. Recovery buffers deltas, obtains a snapshot, verifies its sequence, replays the buffer and only then returns to healthy state.

## Verification

Venue fixtures cover duplicates, gaps, out-of-order deltas, crossed/negative levels, snapshot races and reconnect. Golden books and property tests validate every update; benchmarks report updates/second, allocation count and cache behavior without weakening gap detection.

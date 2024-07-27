# Custom file market-data adapter plan

Import user CSV initially and Parquet natively through an explicit mapping schema: timestamp format/timezone, OHLCV columns, optional VWAP/count, symbol/instrument, source timeframe, adjustment/status, delimiter/encoding, and duplicate/gap policy.

Preview/scan performs bounded streaming validation and returns row counts, date range, inferred/declared schema, sample rows, quality issues, and proposed clean output without mutating storage. Import writes an immutable staged dataset, verifies checksum, then atomically registers it. Paths are rooted/canonicalized and filenames sanitized.

Port Jesse normalize/preview/clean/import/export behavior and tests for timestamp parsing, invalid candles, sorting/deduplication, bounded gap tails, open-before-first/close-afterward legacy imputation classification, cancellation, partial failure, and safe resume. Never load an unbounded upload into memory.

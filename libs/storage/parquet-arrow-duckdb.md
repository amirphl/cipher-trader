# Parquet, Arrow, and DuckDB submodule plan

Define canonical schemas and partitioning for bars, trades, quotes, books, alternative-data observations/revisions, features, equity, optimization/scenario outputs, TCA/calibration artifacts and golden fixtures. Include schema version, instrument/entity/source/catalog identity, event/effective/publication/availability time units, exact decimal encoding, quality/provenance, physical/semantic lineage and checksums.

Apache arrow-rs handles tabular interchange and Parquet I/O. DuckDB is wrapped through its stable C API for filtering/grouping/report queries; internal Rust interfaces are forbidden. Simulation converts requested intervals into compact Jesse-owned SoA arrays and releases analytical handles before hot replay.

Tests cover schema evolution, projection/filter pushdown, partition pruning, missing columns, corrupt files, exact decimals, timezone/timestamp units, deterministic ordering, checksums, large scans, and DuckDB errors. Historical input is immutable and content-addressed where feasible.

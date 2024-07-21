# `storage` library plan

## Responsibility

Implement persistence ports for PostgreSQL metadata/operational history, Arrow/Parquet artifacts, DuckDB queries, journal segments, snapshots, migrations, retention, export/import and repository transactions. `storage/continuous-ingestion-and-compaction` owns atomic high-rate dataset publication, small-file compaction, staging, physical manifests, object storage and hot/cold restore. `dataset` owns catalog/version/lineage meaning and `journal` owns durable record semantics; storage owns bytes and transactions.

## Storage separation

PostgreSQL stores users/auth metadata, configurations, strategy/plugin metadata, session/job records, query projections, credentials references, templates/tabs, reports and experiment/optimization metadata. Parquet stores immutable raw/derived market data, results, features and scenarios under dataset manifests. DuckDB uses its stable C API behind a small RAII adapter for analytical queries. Live journal persistence is independent of reporting-database availability.

## Repository rules

Repositories accept/return explicit records or domain snapshots and do not create active-record domain objects. Transactions, idempotency keys, optimistic versions, pagination, filter ordering, and not-found/conflict errors are declared. Secrets are never stored as plaintext fields; only encrypted payloads or provider references are allowed.

## Journal and snapshots

Journals are append-only, checksummed, versioned, segmented, fsync-policy-aware, and recoverable after torn writes. Snapshots are atomic, versioned, checksummed, tied to journal sequence/config/catalog/plugin versions, and migratable. Retention cannot remove the recovery chain still required by a live session.

## Migration and verification

Map every Peewee model/repository/migrator, candle database behavior, live chart/equity records, session filters, templates/tabs, and safe E2E schema guards. Test migrations up/down where supported, crash boundaries, corrupt files, database outages, concurrent requests, idempotent writes, and large data scans.

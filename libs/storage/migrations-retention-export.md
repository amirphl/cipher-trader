# Migrations, retention, import, and export submodule plan

Maintain ordered idempotent schema and data migrations with preconditions, backups/rollback policy, online/offline classification, checksums, and application compatibility ranges. Startup reports pending/incompatible migrations; it does not silently perform risky changes in production.

Retention policies distinguish recoverability-critical journals/snapshots, regulatory/audit data, operational orders/trades/logs, targets/allocation/algorithm/model decisions, research metadata/calibration artifacts, licensed raw/alternative data, physical compaction generations, backups and reproducible large artifacts. Purge APIs support scope, age, dry-run/count, authorization, audit, open-session/lineage/legal-hold/restore-chain protection and retryable chunking.

Legacy importers map Peewee/PostgreSQL sessions, orders, trades, templates, credentials metadata, and candle data into new records with validation/reconciliation reports. Exports use safe filenames and streaming JSON/CSV/Parquet bundles with manifest/checksums. Tests cover partial migration/import, resume, old versions, and destructive guards.

# PostgreSQL repositories submodule plan

Use libpqxx with explicit repository interfaces and transactions; no C++ ORM or active record. Define schemas for users/auth metadata, strategies/plugins/models/approvals, configurations, sessions/jobs, orders/fills/trades, targets/allocation/netting attribution, execution algorithms/TCA, scenario-risk snapshots, credential references, datasets/physical manifests/compaction/restore, calibration/routing artifacts, templates/tabs, chart metadata, report/artifact references, audit/failover/restore evidence and research state.

Repositories declare stable sort/pagination, filters, optimistic version, idempotency, not-found/conflict errors, connection/transaction boundaries, and retry safety. Large candle/scenario/equity payloads belong in Parquet/files, not text JSON columns. Exact decimals use lossless database types/encodings.

Map all Peewee models and repository behaviors, including notes/state/status, live equity/chart metadata, route/period templates, open tabs, soft deletes, purge, and safe E2E schemas. Integration tests use real PostgreSQL for constraints, transactions, migrations, outages, concurrency, and query plans.

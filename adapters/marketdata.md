# Historical and external market-data adapter family plan

Implement the `HistoricalCandleProvider` and future trade/quote/book provider ports with typed capabilities, explicit half-open ranges, pagination cursor, normalized batches, quality summary, catalog search, credentials reference, progress/cancellation, and retry classification.

Provider responses are normalized to marketdata events and immutable Parquet datasets. Import resumes from verified stored ranges/checksums, never inferred success. Gaps remain classified; optional backfill or synthetic repair is policy-driven and marked. Redis progress failure is nonfatal only when durable job status remains available.

Contract tests are shared across all providers: request validation, exact boundaries, ordering/deduplication, empty and partial pages, next cursor/timestamp, errors/rate limits, cancellation, resume, credentials, catalog, and deterministic checksums.

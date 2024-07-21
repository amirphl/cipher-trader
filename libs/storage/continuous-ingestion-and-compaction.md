# Continuous ingest, compaction, and data-platform scaling submodule plan

## Responsibility

Define durable high-rate raw/normalized dataset publication and lifecycle beyond Parquet file formats. The dataset library owns meaning; journal/recorder own source capture; this storage plan owns physical ingest, compaction, retention tiers, and query behavior.

## Ingest and publication

Writers stream bounded batches into private staging partitions with schema/catalog/checksum manifests. Atomic catalog publication makes immutable partitions visible only after durability and quality gates. Retries use idempotent partition identities. Late/corrected input creates new versions or revision partitions rather than mutating published raw facts.

Partitioning declares time bucket, venue/provider, instrument/entity grouping, event kind, and maximum file/row-group sizes. High-cardinality books/options chains use bounded fan-out and avoid one tiny file per update. Backfills and catch-up use separate write quotas so live ingest remains healthy.

## Compaction and small-file control

Compaction reads immutable inputs, writes new checksummed files, validates counts/schema/quality and deterministic ordering, then atomically updates a derived physical manifest. Raw semantic versions remain traceable even when physical layout changes. Failed compaction leaves the prior readable set intact and cleans staged artifacts under retention policy.

Schedule compaction by file count/age/size and query/write pressure, with CPU/memory/disk/network quotas. Manifests include sort order, row-group statistics, bloom/dictionary support where appropriate, min/max timestamps, and partition-pruning metadata without assuming unsorted external facts.

## Hot/cold retention and object storage

Retention distinguishes recovery-critical journals, licensed raw feeds, normalized immutable datasets, derived features, query projections, and temporary staging. Hot local storage supports active replay/research; colder object storage holds versioned artifacts with checksum/encryption/restore metadata. Cache identity is content-based and survives restarts.

Deletion requires authorization, dependency/lineage and legal/recovery checks, dry-run, chunking, and audit. Restoring a cold dataset verifies every referenced partition and catalog before execution.

## Performance and failure evidence

Benchmark sustained/burst ingest, write amplification, files per day, manifest size, compaction time/debt, query pruning, cache hit/restore, concurrent readers/writers, and recovery. Inject disk full, partial upload, stale catalog, duplicate publish, corrupt file, slow object store, compaction crash, and retention race. Acceptance requires atomic visibility, no silent loss, bounded resource use, and reproducible dataset selection.

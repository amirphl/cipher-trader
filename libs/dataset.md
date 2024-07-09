# `dataset` library plan

## Responsibility

Own immutable dataset identity, catalogs, schemas, partition manifests, version lineage, quality status and queries. Storage supplies bytes/transactions; aggregation and features create derived versions; dataset defines what those artifacts mean.

## Identity and lifecycle

A `DatasetVersion` contains content/partition hashes, source, schema version, instruments/entities/fields/time range, reference-data version, correction/revision and availability lineage, physical-manifest identity, quality report and creation provenance. Published versions never mutate. Corrections, resampling, alternative-data revisions, feature generation and compaction create descendants or new physical manifests with explicit semantic identity.

## Verification

Catalog operations are idempotent and transactional. Tests cover hash stability, partition replacement attempts, concurrent publication, lineage cycles, schema evolution, quality gating and reproducible selection. No research run may reference an unversioned path or “latest” without resolving and recording its exact version.

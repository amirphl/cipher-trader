# Data-platform and point-in-time research test plan

## Alternative data

Fixtures cover initial/revised/backfilled fundamentals, estimates, macro embargo/release times, duplicate/conflicting news, sentiment model lineage, borrow availability and on-chain finality/reorg. Bitemporal queries prove effective-time versus availability-time selection and unknown-publication handling. Entity mapping covers issuer/symbol/instrument/chain changes and ambiguity quarantine.

Leakage tests place publication, correction and availability inside/outside train/validation/test and outcome/embargo horizons. Live and historical feature graphs must return the same admissible values under identical recorded availability.

## Ingest and compaction

Contract tests verify staged atomic publication, idempotent retries, immutable raw versions, late revisions, deterministic compaction and lineage-preserving physical manifests. Counts/checksums/schema and source cursors survive compaction. Failed compaction leaves the prior readable set intact.

Fault tests inject disk full, partial upload, object-store timeout, duplicate/stale manifest, corrupt file, writer crash, compaction crash, cache poisoning and retention race. Concurrent reader tests prove stable dataset-version selection during new publication and compaction.

Benchmarks use sustained/burst trades/quotes/books and large option chains, measuring write amplification, small files, compaction debt, manifest size, pruning, scan/query latency, cache/restore and resource quotas. Distributed tests vary locality, caches, worker counts, network failures, preemption and coordinator loss while preserving result fingerprints.

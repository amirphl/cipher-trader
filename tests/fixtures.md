# Fixture and golden-data package plan

Store small immutable inputs and expected outputs with manifest: source/license, schema version, checksum, Jesse commit and dependencies, strategy/config/catalog/model versions, seed, generation command description, and compatibility classification.

Fixture families include exact arithmetic; calendars/DST/holidays; dense/sparse multi-instrument bars; watermarks/heartbeats/timeout closure; opening gaps; spot/futures accounting; targets/allocation/netting; execution algorithms/TCA; partial/protective/reduce-only orders; liquidation; scenario risk/model governance; provider/venue payloads and real execution calibration; books; indicators; metrics; alternative-data revisions; research scenarios; API/frontend schemas; ingest/compaction/object-store manifests; journal/snapshot versions; failover/backup restore; and crash/recovery sequences.

Prefer Parquet for historical arrays and canonical JSON/MessagePack only where appropriate. Large/proprietary data is not committed without license; use deterministic generators plus checksums. Updating expected output requires reviewable diff and rationale, never blanket regeneration.

# Derived-data submodule plan

Register bars, transformed events, features and labels as immutable descendants of raw datasets. The transformation manifest includes graph/aggregator version, parameters, numerical mode, code/build identity and all parents.

Incremental append is published as a new version with verified partition lineage. Backfills/corrections/alternative-data revisions invalidate descendants by identity rather than deleting them. Physical compaction creates a new physical manifest while preserving semantic dataset identity and source/checksum lineage. Tests prove cache reuse only for identical transformations, compaction preserves query results and complete provenance runs from result to raw input.

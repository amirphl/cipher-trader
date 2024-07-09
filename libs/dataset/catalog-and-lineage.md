# Dataset catalog and lineage submodule plan

Index immutable versions by typed dataset identity, source, instrument set, time range, schema and quality. Store parent edges and transformations as an acyclic provenance graph with artifact checksums and producer versions.

Registration verifies manifests before atomic publication. Discovery may resolve aliases such as latest-approved, but execution persists the resolved immutable ID. Tests cover missing partitions, corrected data, lineage traversal and repository rebuild from manifests.

# Effective-dated catalog submodule plan

Represent facts with valid-time intervals, recorded-at provenance and immutable catalog version. Updates append corrections or new intervals; they do not rewrite history invisibly. Queries require an explicit as-of instant and define boundary inclusivity.

Imports validate overlapping schedules, missing required facts and retroactive corrections. Property tests exercise interval splitting, catalog snapshots and concurrent readers. Dataset lineage records the exact catalog version used during normalization or simulation.

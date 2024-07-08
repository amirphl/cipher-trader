# Historical-dataset validation submodule plan

Scan immutable candidate datasets for coverage gaps, duplicates, timestamp regressions, schema/reference mismatches, invalid bars/books and suspicious jumps. Results are versioned artifacts linked to exact partitions and rule sets.

Repairs create new derived dataset versions with transformation lineage; raw versions remain intact. Research configuration declares minimum quality status. Tests use seeded corruption and verify deterministic reports independent of scan parallelism.

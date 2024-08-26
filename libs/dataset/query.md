# Research query submodule plan

Provide typed filters for venue/provider, permanent instrument/entity ID or alias-as-of, fields, effective/observation time range, publication/availability knowledge boundary, revision policy, quality and dataset version. Return Arrow-compatible batches with schema/provenance metadata; projection and predicate pushdown occur where storage supports them. Alternative-data queries require an explicit point-in-time/revision policy and label unknown availability.

Queries never silently combine incompatible versions or reference catalogs. Limits, cancellation, memory quotas and deterministic ordering are explicit. Tests cover boundary timestamps, partition pruning, missing fields, alias resolution, authorization and Rust/Python parity.

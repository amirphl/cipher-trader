# Arrow interoperability submodule plan

Own mappings between domain column schemas and Arrow arrays/tables/streams for Rust, Python, DuckDB and Parquet. Define buffer ownership, alignment, null semantics, dictionary metadata, chunk boundaries and zero-copy eligibility.

Zero-copy is a measured goal, not a blanket claim: unavoidable conversions are explicit and counted. Lifetime guards prevent consumers outliving mapped data. Round-trip fixtures and memory/copy benchmarks cover all public research schemas.

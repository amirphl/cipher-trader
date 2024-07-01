# Architecture Decision Record plan

## Accepted implementation-foundation records

The initial accepted ADRs are indexed in `docs/adr/README.md`: canonical-first/early venue delivery, strict versus low-latency durability, watermark boundaries, central allocation/netting and measured deterministic scaling. These records are linked from the normative specifications, package manifest, tests and first vertical slice.

## Required future records

Create or accept ADRs before affected implementation for modular monolith and process topology; exact numeric representation/rounding beyond the base contract; instrument/venue/mechanism and each new asset class; market-data source exceptions; OMS/execution-algorithm/multi-leg policies; historical Arrow/Parquet/DuckDB and object-store/compaction layouts; PostgreSQL repositories; versioned plugin C ABI and each public SDK; venue capabilities; API/frontend compatibility; Python sidecars; DEX signing/reorg; options analytics; remote research/data locality; portfolio optimizer/TCA feedback; scenario/model-governance methods; high availability/fencing; low-latency/colocated deployment; and release/dependency reproducibility.

ADR proposals include concrete invariants, alternatives, operational/security consequences, migration and test consequences. Cross-module reviewers sign off accounting, execution, portfolio/risk, security and migration decisions. The implementation traceability matrix links requirements and tests to ADRs; an ADR cannot be marked accepted with unresolved contradiction to `plan.md` without explicitly superseding the relevant decision. Accepted ADRs are immutable except status/links; changes supersede them and update all dependent artifacts together.

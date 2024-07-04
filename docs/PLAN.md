# Product and engineering documentation plan

Maintain architecture overview, canonical terminology, dependency graph, normative trading-semantics specifications, accepted ADRs, public strategy/API/plugin contracts, independently versioned event/journal/dataset/config/worker schemas, adapter capability/certification matrix, configuration/provenance reference, security/threat models, performance objectives/profiles, simulation-calibration evidence, portfolio/execution/scenario-risk/model-governance references, high-availability/backup/RTO/RPO runbooks, frontend/operator workflows, recovery/reconciliation, migration guides, releases and implementation-entry artifacts.

Documentation is versioned with the product and generated contract references link back to owning schemas. User docs distinguish backtest assumptions from live guarantees and explain exact rounding, calendars, data quality, simulation versions, and reproducibility. Adapter docs state support level and known limits per product/environment.

CI checks links, referenced target/files, manifest coverage, and examples once code exists. Planning docs remain historical inputs; accepted ADRs and versioned product docs become implementation authority. No sensitive endpoint/account examples or secrets are committed.

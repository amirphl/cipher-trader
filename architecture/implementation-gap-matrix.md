# Implementation-review gap and traceability matrix

## Purpose

This matrix records every conclusion from the full documentation review and assigns an owner, delivery priority and proof surface. P0 is required for the canonical implementation foundation, P1 builds the professional platform with the core rewrite, and P2 matures scale/asset coverage after stable contracts. The repository remains documentation-only until the next implementation step.

| Gap/conclusion | Owning documents and modules | Priority and proof |
| --- | --- | --- |
| No executable system, build, fixtures or performance evidence | `architecture/implementation-readiness.md`, `delivery/first-vertical-slice.md`, `delivery/implementation-order.md` | P0; build/test matrix and tiny deterministic vertical slice in grouped ordered units |
| Semantics files were placeholders | `docs/spec/*`, `docs/spec/README.md` | P0; versioned normative rules, transition tables and conformance fixtures |
| Equal-time atomicity lacked live boundary closure | `docs/spec/event-ordering.md`, `docs/adr/0003-watermark-boundaries.md`, `libs/engine/event-sequencer.md` | P0; idle/heartbeat/skew/timeout/late-correction parity |
| No accepted ADRs or canonical artifact inventory | `docs/adr/*`, `architecture/schema-artifact-catalog.md`, `architecture/adrs.md` | P0; accepted foundation records and schema/compatibility CI |
| Performance goals lacked numeric targets and capacity envelopes | `architecture/performance-objectives.md`, `benchmarks/PLAN.md`, `delivery/performance-ci.md` | P0/P1; named-hardware SLOs through p99.99 and saturation tests |
| Strict durability conflicted with no-filesystem hot-path wording | `docs/adr/0002-durability-profiles.md`, `architecture/performance-tiers.md` | P0; crash-at-every-journal/send-boundary and no silent downgrade |
| Single-writer capacity needed measurement and a scale-out seam | `architecture/scaling-and-partitioning.md`, `docs/adr/0005-measured-deterministic-scaling.md` | P0/P2; realistic global-risk benchmarks and topology-invariant results |
| Jesse parity did not establish execution realism | `architecture/simulation-calibration.md`, `docs/spec/fill-semantics.md`, `libs/transaction-cost/analysis-and-feedback.md` | P1; captured real orders, out-of-sample calibration and sensitivity reports |
| Missing target portfolios, rebalancing, capital allocation and optimizers | `libs/portfolio-construction.md`, `libs/portfolio-construction/targets-and-rebalancing.md` | P1/P2; constraints, infeasibility, residuals and exact target projection tests |
| Missing cross-strategy netting, self-trade prevention and virtual fills | `libs/portfolio-construction/allocation-and-netting.md`, `docs/adr/0004-allocation-and-netting.md` | P1; demand/attribution/reservation conservation and cancel-race recovery |
| Missing professional execution algorithms and smart routing | `libs/execution/algorithms.md` | P1/P2; schedule/state-machine, multi-leg, restart and calibrated venue tests |
| TCA needed execution-quality benchmarks and routing feedback | `libs/transaction-cost/analysis-and-feedback.md`, `tests/portfolio-and-execution.md` | P1; independent shortfall/markout/opportunity-cost fixtures and artifact-gated feedback |
| Risk was mainly actual limits and descriptive metrics | `libs/risk/scenario-and-portfolio-risk.md` | P1/P2; VaR/expected-shortfall references, historical/hypothetical/reverse stress and pre-trade projection |
| ML lacked production lifecycle and drift controls | `libs/model-governance.md`, `tests/scenario-risk-and-model-governance.md` | P1/P2; signed approval, champion/challenger, drift, fallback and rollback |
| Alternative/fundamental data needed point-in-time revisions | `libs/alternative-data.md`, `tests/data-platform-and-point-in-time.md` | P1/P2; bitemporal availability, entity mapping and leakage fixtures |
| HA/DR lacked fencing, RTO/RPO and restore drills | `architecture/high-availability-and-disaster-recovery.md`, `architecture/availability-and-recovery.md` | P1/P2; split-brain, host/site loss and measured recovery drills |
| Tick/book storage lacked ingest/compaction/object-store engineering | `libs/storage/continuous-ingestion-and-compaction.md` | P1/P2; atomic publication, small-file/compaction debt and fault benchmarks |
| Distributed research needed data locality and immutable caches | `libs/scheduler/distributed-and-data-locality.md` | P2; local/remote/cache/preemption result parity |
| Operational/research UI lacked owning workflows | `apps/dashboard.md`, `tests/frontend-and-operator-workflows.md` | P1; blotter, risk, lineage, experiments, deployment and replay E2E |
| Colocated HFT needed an optional deeper profile | `architecture/low-latency-live.md`, `docs/linux-performance.md`, `tools/profiling.md` | P2; PGO/IRQ/huge-page/NIC/PTP/kernel-bypass measurements and rollback |
| Live and external risks arrived too late in the roadmap | `docs/adr/0001-canonical-first-and-early-venue.md`, `delivery/migration.md`, `delivery/first-vertical-slice.md` | P0/P1; early captured/public/private/paper/shadow track before live canary |
| Accelerated replay needed explicit eligibility and fallback | `architecture/implementation-readiness.md`, `architecture/trading-semantics.md`, `libs/engine.md` | P0/P1; capability analysis, per-flag differential fingerprints and visible canonical fallback |
| Multi-asset tags did not equal full asset support | `architecture/asset-class-rollout.md`, `libs/instruments.md`, `libs/reference-data/corporate-actions.md` | P1/P2; per-family support matrix, lifecycle ledgers, valuation/risk and venue certification |
| New capabilities needed integrated proof and release evidence | `tests/*`, `architecture/production-readiness.md`, `delivery/ci.md`, `delivery/release.md` | Continuous; requirement-to-fixture/benchmark/runbook evidence ledger |

## Maintenance

A future review conclusion must be added here with one authoritative owner and linked proof. Module implementation cannot mark a row complete from a tagged type or placeholder alone. Closure requires the named contracts, schemas, tests, benchmarks/calibration, operational documentation and migration/compatibility evidence appropriate to the row.

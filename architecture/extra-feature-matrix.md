# `extra.md` requirements traceability matrix

## Purpose and acceptance rule

This matrix makes every numbered section of `extra.md` an auditable requirement. The primary owner defines the contract; supporting plans may refine implementation or verification but may not create a second source of truth. A requirement is covered only when its owner has contract tests or a documented future-phase acceptance gate. Priority follows `extra.md`: P0 is designed before implementation, P1 is built with the core rewrite, and P2 remains an explicit extension seam rather than an accidental promise.

| Sections | Requirement group | Primary planning owners | Priority and proof |
| --- | --- | --- | --- |
| 1–2 | canonical/accelerated engines and formal semantics | `architecture/trading-semantics.md`, `docs/spec/*`, `libs/engine.md` | P0; differential mode-parity suite |
| 3–6 | tick-first events, order books, feed gaps, data quality | `libs/marketdata.md`, `libs/orderbook/*`, `libs/data-quality/*` | P0/P1; feed reconstruction and corruption fixtures |
| 7–8 | effective-dated reference data and permanent symbology | `libs/reference-data/*`, `libs/instruments.md` | P0; as-of and alias property tests |
| 9–10 | four timestamps and clock synchronization | `libs/time/*` | P0/P1; jump, drift, offset and replay tests |
| 11–14 | microstructure fidelity, latency, impact and transaction costs | `libs/microstructure/*`, `libs/latency.md`, `libs/transaction-cost/*` | P1/P2; calibrated golden scenarios and ledgers |
| 15–17 | strategy runtime modes, watchdog and stable SDK | `libs/strategy/runtime-modes.md`, `watchdog.md`, `state-and-reload.md`, `libs/plugin/abi-and-sdk.md` | P0/P1; crash, timeout and compatibility tests |
| 18–19 | Python research SDK and zero-copy interoperability | `libs/interop/python.md`, `libs/interop/arrow.md` | P1; ownership, lifetime and copy-budget tests |
| 20–23 | dataset catalog/versioning, experiments and manifests | `libs/dataset/*`, `libs/experiment/*` | P0/P1; immutable lineage and reproduction tests |
| 24–25 | addressable deterministic RNG and floating-point modes | `libs/rng/*`, `libs/numeric/numerical-modes.md` | P0; worker-count and CPU-path parity vectors |
| 26–30 | SIMD, dispatch, allocation, cache layout | `libs/simd/*`, `libs/core/memory-and-layout.md` | P1/P2; scalar differential and allocation budgets |
| 31–32 | hot/cold split, affinity, NUMA and scheduler control | `libs/core/memory-and-layout.md`, `libs/scheduler/*` | P1/P2; topology and oversubscription tests |
| 33–38 | reporting isolation, streaming analytics, feature graph/cache | `libs/analytics.md`, `libs/feature/*`, `libs/indicators/*` | P1; batch/stream parity and cache-key tests |
| 39–40 | layered parallelism, resource manager and worker protocol | `libs/scheduler/*`, `libs/worker/*`, `apps/researchd.md` | P1; quotas, lease, retry and topology-independent results |
| 41–43 | workload-specific encodings and protocol isolation | `libs/protocols/*`, `architecture/contracts-and-versioning.md` | P0/P1; conformance and compatibility fixtures |
| 44 | optional Aeron behind transport abstraction | `libs/transport/message-transport.md` | P2; in-process/Unix parity before Aeron evaluation |
| 45 | durable schema evolution | `libs/journal/schema-evolution.md` | P0; old-reader/new-reader compatibility corpus |
| 46–48 | raw recorder and exact record/replay debugging | `apps/recorderd.md`, `libs/journal/*`, `libs/replay/*` | P1; production-like journal replays exactly |
| 49–50 | strategy snapshots and future safe hot reload | `libs/strategy/state-and-reload.md` | P1/P2; restart first, hot reload not a v1 promise |
| 51–52 | deep reconciliation and effectively-once transitions | `libs/execution/reconciliation.md`, `libs/order-management/idempotency.md` | P0/P1; reconnect and duplicate-event state tests |
| 53–54 | hierarchical limits and independent kill switch | `libs/risk/hierarchical-limits.md`, `independent-kill-switch.md` | P0/P1; out-of-loop trip and action verification |
| 55–57 | shadow, A/B shadowing and live/backtest drift | `libs/simulation/paper-and-shadow.md`, `tests/mode-parity.md` | P1; shared-input comparison reports |
| 58–60 | performance CI, Tracy and Linux tooling | `benchmarks/PLAN.md`, `delivery/performance-ci.md`, `tools/profiling.md`, `docs/linux-performance.md` | P1; baselined regression gates |
| 61–65 | health, plane isolation, backpressure, quotas, degradation | `libs/observability/health.md`, `architecture/runtime-resilience.md`, `libs/transport/backpressure.md`, `libs/scheduler/resource-manager.md` | P0/P1; failure-policy matrix and chaos tests |
| 66–68 | chaos, fuzzing and model-checked state machines | `tests/recovery-chaos.md`, `tests/fuzz-security.md`, `tests/state-machine-models.md` | P1; generated transitions and minimized failures |
| 69–70 | statistical validation and leakage prevention | `libs/statistics/*`, `tests/statistical-validation.md` | P1/P2; synthetic truth and temporal split tests |
| 71–72 | portfolio strategies and factor/exposure model | `libs/strategy/portfolio-strategies.md`, `libs/portfolio/factor-exposures.md` | P0/P1; multi-asset atomic-boundary scenarios |
| 73–75 | centralized valuation, curves and corporate actions | `libs/valuation/*`, `libs/reference-data/corporate-actions.md` | P1/P2; as-of valuation and adjustment fixtures |
| 76 | DEX-native simulation | `libs/simulation/dex.md` | P2; forked-chain and adversarial ordering scenarios |
| 77–78 | generic aggregation and transformation pipelines | `libs/aggregation/*`, `libs/feature/pipeline.md` | P1; batch/stream and restart parity |
| 79 | Arrow-native research query API | `libs/dataset/query.md`, `libs/interop/python.md` | P1; predicate/schema/lifetime tests |
| 80–81 | batch CLI and stable machine output | `apps/cipher.md`, `tools/batch-cli.md` | P1; noninteractive end-to-end contracts |
| 82–84 | typed config, provenance and feature flags | `libs/core/configuration.md`, `libs/core/feature-flags.md` | P0/P1; unknown-field and precedence tests |
| 85–86 | independent contract versions and deprecation | `architecture/contracts-and-versioning.md` | P0; compatibility matrix gates |
| 87 | supply-chain security | `delivery/supply-chain-security.md` | P1; SBOM, scan, lock and signature artifacts |
| 88–89 | signed plugins and secret-safe values | `libs/plugin/trust-policy.md`, `libs/security/secrets.md` | P1/P2; policy and redaction tests |
| 90 | deployment performance profiles | `architecture/performance-tiers.md` | P0; profile-specific defaults and SLOs |
| 91 | expanded package/process taxonomy | `architecture/package-manifest.md` | P0; dependency graph validation |
| 92–94 | hot-path, research-path and tiered architecture | `architecture/performance-tiers.md`, `architecture/system.md` | P0/P1; tier-specific budgets |
| 95 | quantitative production gates | `architecture/production-readiness.md` | continuous; evidence ledger required for release |
| 96 | P0/P1/P2 sequencing | `delivery/extra-roadmap.md` | all phases; prerequisites enforced |
| 97 | ten central additions | this matrix and the ten referenced owner groups | tracked as program-level acceptance themes |
| 98 | implementation-readiness and professional-platform additions | `architecture/implementation-gap-matrix.md` and its named owner groups | P0/P1/P2; every review conclusion linked to contracts, implementation phases and proof |

## Coverage maintenance

Every future edit to `extra.md` must add or revise a row. Package renames require an atomic matrix and manifest update. Deferred P2 requirements still require reserved domain vocabulary, version seams, and fixture formats; they must not leak speculative third-party types into public contracts. Section 98 delegates its detailed row-level closure to `architecture/implementation-gap-matrix.md`; both matrices and `architecture/production-readiness.md` are reviewed together.

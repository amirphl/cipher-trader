# Cipher Trader Documentation Index

Quick reference for every Markdown document in this repository, grouped by directory. Each entry links to the file with a one–two line summary of its purpose. Paths are relative to the repository root (`cipher-trader/`).

- [INDEX.md](INDEX.md) — This documentation index.

## Root

- [README.md](README.md) — Entry point for the Rust edition 2024 rewrite planning set; defines the document authorities (`plan.md`, `extra.md`, `third-party.md`) and the role of the pinned Jesse reference checkout.
- [COMPATIBILITY.md](COMPATIBILITY.md) — Executable compatibility classifications and limits established by the frozen IP-00 oracle fixture.
- [BEHAVIOR.md](BEHAVIOR.md) — Observed order, accounting, metric, normalization, and reproduction behavior for the accepted fixture.
- [plan.md](plan.md) — Base architectural authority: the "Jesse Next" objective to preserve Jesse's behavior/UX as a multi-asset Rust edition 2024 quantitative research and execution platform.
- [extra.md](extra.md) — Quantitative-platform requirements addendum; refines `plan.md` with professional quant/trader features (P0/P1/P2 priorities).
- [third-party.md](third-party.md) — Dependency authority: maps Python dependencies to Rust crates, internal implementations, isolated compatibility services, or removal.

## architecture/ — system architecture plans

- [architecture/system.md](architecture/system.md) — Mission and top-level architecture: Rust edition 2024 modular monolith with deterministic canonical and accelerated research engines surrounded by ports/adapters.
- [architecture/trading-semantics.md](architecture/trading-semantics.md) — Relationship between the normative `docs/spec` specifications and runtime implementations; two engines, one observable model.
- [architecture/terminology.md](architecture/terminology.md) — Canonical domain glossary: asset, instrument, venue, execution mechanism, account, portfolio, ledger.
- [architecture/boundaries.md](architecture/boundaries.md) — Enforceable module boundaries via Cargo targets and public Rust module surfaces; dependency layering and cycle prohibition.
- [architecture/data-ownership.md](architecture/data-ownership.md) — Ownership and concurrency model: single-writer session objects, immutable snapshots, worker-owned sockets/buffers.
- [architecture/events-and-determinism.md](architecture/events-and-determinism.md) — Event contract: typed immutable facts vs commands/intents, timestamps, determinism requirements.
- [architecture/quality-attributes.md](architecture/quality-attributes.md) — Cross-cutting quality budgets: correctness, determinism, durability, observability, security.
- [architecture/runtime-resilience.md](architecture/runtime-resilience.md) — Data-plane/control-plane isolation and explicit failure policy per dependency and queue.
- [architecture/availability-and-recovery.md](architecture/availability-and-recovery.md) — Failure domains, health states, and session recovery behavior.
- [architecture/high-availability-and-disaster-recovery.md](architecture/high-availability-and-disaster-recovery.md) — Single-active ownership, fencing epochs, standby promotion, split-brain prevention.
- [architecture/scaling-and-partitioning.md](architecture/scaling-and-partitioning.md) — Single-writer default, capacity qualification before internal concurrency, deterministic partitioning.
- [architecture/performance-tiers.md](architecture/performance-tiers.md) — Engineering tiers (0–4) for optimization priority and deployment profiles (research/standard live/low-latency).
- [architecture/performance-objectives.md](architecture/performance-objectives.md) — Required service-level objectives and capacity/durability budgets per profile on reference hardware.
- [architecture/low-latency-live.md](architecture/low-latency-live.md) — Optional microsecond-sensitive colocated deployment profile: CPU isolation, NUMA, huge pages, rollback runbooks.
- [architecture/security.md](architecture/security.md) — Trust boundaries, secrets/signing isolation, and secure-by-default design rules.
- [architecture/contracts-and-versioning.md](architecture/contracts-and-versioning.md) — Independently versioned public contracts (Strategy SDK, plugin ABI, REST/WS, journal, schemas) and compatibility policy.
- [architecture/adrs.md](architecture/adrs.md) — ADR process: required records, immutability/supersession rules, link to `docs/adr/`.
- [architecture/schema-artifact-catalog.md](architecture/schema-artifact-catalog.md) — Maps documentation contracts to machine-readable canonical schemas and generated artifacts.
- [architecture/baseline.md](architecture/baseline.md) — Frozen planning inputs: pinned Jesse commit and SHA-256 identities of the authoritative documents.
- [architecture/compatibility.md](architecture/compatibility.md) — Jesse compatibility baseline, behavior classification (required parity vs improvement), and migration policy.
- [architecture/source-coverage.md](architecture/source-coverage.md) — Completeness ledger mapping every Jesse source package to a target owner.
- [architecture/legacy-feature-matrix.md](architecture/legacy-feature-matrix.md) — Detailed per-subsystem migration matrix expanding `source-coverage.md`.
- [architecture/extra-feature-matrix.md](architecture/extra-feature-matrix.md) — Traceability matrix making every `extra.md` section an auditable P0/P1/P2 requirement.
- [architecture/implementation-gap-matrix.md](architecture/implementation-gap-matrix.md) — Review conclusions with owners, delivery priorities, and proof surfaces.
- [architecture/implementation-readiness.md](architecture/implementation-readiness.md) — Implementation-entry scope and artifact readiness plan for the first vertical slice.
- [architecture/package-manifest.md](architecture/package-manifest.md) — Target package manifest: every app/sidecar/library with first delivery phase and role.
- [architecture/asset-class-rollout.md](architecture/asset-class-rollout.md) — Per-asset-class coverage levels and the initial/pilot rollout sequence.
- [architecture/simulation-calibration.md](architecture/simulation-calibration.md) — Realism-validation capture program and promotion evidence separating compatibility from realism.
- [architecture/production-readiness.md](architecture/production-readiness.md) — Evidence ledger defining what production readiness means; no milestone assertions without proof.

## docs/ — product documentation and normative specs

- [docs/PLAN.md](docs/PLAN.md) — Master plan for product/engineering documentation coverage.
- [docs/linux-performance.md](docs/linux-performance.md) — Safe diagnostic recipes for Linux profiling, kernel/network observation, affinity/NUMA experiments.
- [docs/spec/README.md](docs/spec/README.md) — Overview of the normative, implementation-independent version-1 trading-semantics specification set.
- [docs/spec/event-ordering.md](docs/spec/event-ordering.md) — Normative event-ordering contract: source facts vs commands vs effects, watermark boundaries.
- [docs/spec/order-lifecycle.md](docs/spec/order-lifecycle.md) — Normative order state model and quantity identities that adapters must normalize into.
- [docs/spec/fill-semantics.md](docs/spec/fill-semantics.md) — Normative fill and execution-simulation semantics, including look-ahead/visibility rules.
- [docs/spec/position-accounting.md](docs/spec/position-accounting.md) — Normative double-entry ledger and position/accounting semantics.
- [docs/spec/margin-semantics.md](docs/spec/margin-semantics.md) — Normative margin, collateral, and liquidation semantics with immutable evaluation boundaries.
- [docs/spec/bar-semantics.md](docs/spec/bar-semantics.md) — Normative bar/derived-aggregation semantics with immutable lineage.
- [docs/spec/time-semantics.md](docs/spec/time-semantics.md) — Normative timestamp domains (exchange, gateway, normalized, monotonic, processing, effective).
- [docs/spec/numerical-semantics.md](docs/spec/numerical-semantics.md) — Normative exact-decimal representation and separation of exact accounting from analytical floating point.
- [docs/adr/README.md](docs/adr/README.md) — Index of accepted Architecture Decision Records.
- [docs/adr/0001-canonical-first-and-early-venue.md](docs/adr/0001-canonical-first-and-early-venue.md) — ADR-0001: build the canonical engine and one exact vertical slice first, with an early thin real-venue path.
- [docs/adr/0002-durability-profiles.md](docs/adr/0002-durability-profiles.md) — ADR-0002: strict and low-latency durability are separate typed profiles.
- [docs/adr/0003-watermark-boundaries.md](docs/adr/0003-watermark-boundaries.md) — ADR-0003: watermark-driven atomic availability boundaries for multi-instrument callbacks.
- [docs/adr/0004-allocation-and-netting.md](docs/adr/0004-allocation-and-netting.md) — ADR-0004: central allocation, netting, and reservation authority across portfolio strategies.
- [docs/adr/0005-measured-deterministic-scaling.md](docs/adr/0005-measured-deterministic-scaling.md) — ADR-0005: scale across sessions/workers first; measure single-writer capacity before internal concurrency.
- [docs/adr/0006-rust-native-implementation.md](docs/adr/0006-rust-native-implementation.md) — ADR-0006: Rust edition 2024, pinned Cargo workspace, compatibility boundaries, and replacement quality gates.

## delivery/ — delivery, CI, and governance plans

- [delivery/README.md](delivery/README.md) — Overview of delivery sequencing and cross-cutting governance plans.
- [delivery/implementation-order.md](delivery/implementation-order.md) — Authoritative dependency-grouped implementation order (IP-00…IP-11 units, gates).
- [delivery/first-vertical-slice.md](delivery/first-vertical-slice.md) — First canonical vertical slice plan: tiny strategy through deterministic engine, exact OMS/ledger, simulated venue, recovery.
- [delivery/migration.md](delivery/migration.md) — Program-level 16-phase migration plan cross-referenced to implementation units.
- [delivery/extra-roadmap.md](delivery/extra-roadmap.md) — P0/P1/P2 roadmap for the `extra.md` quantitative-platform requirements.
- [delivery/build-and-developer-experience.md](delivery/build-and-developer-experience.md) — Rust toolchain, Cargo build/test, formatting, Clippy, coverage, benchmark, fuzz, and consumer workflows.
- [delivery/ci.md](delivery/ci.md) — Continuous integration plan: platform matrix, job inventory, PR gates.
- [delivery/performance-ci.md](delivery/performance-ci.md) — Benchmark baselines and performance-regression CI policy with waiver rules.
- [delivery/dependencies.md](delivery/dependencies.md) — Dependency management policy: Cargo lockfiles, approved role mapping, CVE/license handling.
- [delivery/release.md](delivery/release.md) — Release engineering: versioned binaries/packages, reproducible signed artifacts, SBOM, rollback.
- [delivery/licensing-and-sbom.md](delivery/licensing-and-sbom.md) — License preservation (MIT), NOTICE/THIRD_PARTY_LICENSES, SBOM obligations.
- [delivery/supply-chain-security.md](delivery/supply-chain-security.md) — Pinned dependency graphs, vulnerability/provenance scanning, signed artifacts and plugins.
- [delivery/governance.md](delivery/governance.md) — Repository/ADR governance: required ADRs, architecture checks, change rules.
- [delivery/evidence/ip-00.md](delivery/evidence/ip-00.md) — Current IP-00 real-oracle generation, repeated-verification evidence, and owner-review gate.
- [delivery/evidence/ip-00-ip-01.md](delivery/evidence/ip-00-ip-01.md) — Historical C++ evidence for IP-00/IP-01.
- [delivery/evidence/ip-02.md](delivery/evidence/ip-02.md) — Historical C++ evidence for the exact foundation libraries.
- [delivery/evidence/rust-migration.md](delivery/evidence/rust-migration.md) — Current Rust migration implementation, local verification, oracle corrections, and open external gates.

## apps/ — application plans (thin composition roots)

- [apps/README.md](apps/README.md) — Application overview and responsibility/forbidden-responsibility table.
- [apps/cipher.md](apps/cipher.md) — `cipher` user CLI plan (clap): diagnostics, config validation, scaffolding, import/export.
- [apps/traderd.md](apps/traderd.md) — `traderd` real-time session host for live/paper/shadow trading composition.
- [apps/researchd.md](apps/researchd.md) — `researchd` research job coordinator and worker supervision plan.
- [apps/apid.md](apps/apid.md) — `apid` control-plane REST/WebSocket API server plan (Axum).
- [apps/workerd.md](apps/workerd.md) — `workerd` isolated execution host for backtests, optimization trials, metrics.
- [apps/recorderd.md](apps/recorderd.md) — `recorderd` optional append-only market/account event recorder process.
- [apps/dashboard.md](apps/dashboard.md) — Dashboard and research/operations frontend plan over `apid` contracts.

## libs/ — library implementation plans

Each `<lib>.md` defines the library's responsibility and contract; sibling files are submodule plans.

- [libs/README.md](libs/README.md) — Library planning overview and index of all planned libraries by submodule.
- [libs/core.md](libs/core.md) — `core`: strong IDs, errors, config primitives, version/schema IDs, memory/layout policy. Submodules: [configuration](libs/core/configuration.md), [errors-and-encoding](libs/core/errors-and-encoding.md), [feature-flags](libs/core/feature-flags.md), [identity](libs/core/identity.md), [memory-and-layout](libs/core/memory-and-layout.md), [time compatibility](libs/core/time.md).
- [libs/time.md](libs/time.md) — `time`: timestamp domains, clocks, timezone conversion, sync estimates. Submodules: [timestamps](libs/time/timestamps.md), [synchronization](libs/time/synchronization.md).
- [libs/numeric.md](libs/numeric.md) — `numeric`: shared numerical building blocks (decimals, statistics, DSP). Submodules: [exact-arithmetic](libs/numeric/exact-arithmetic.md), [numerical-modes](libs/numeric/numerical-modes.md), [random-streams facade](libs/numeric/random-streams.md), [statistics-and-dsp](libs/numeric/statistics-and-dsp.md).
- [libs/simd.md](libs/simd.md) — `simd`: narrow SIMD abstraction, CPU dispatch, scalar reference kernels. Submodule: [dispatch-and-kernels](libs/simd/dispatch-and-kernels.md).
- [libs/rng.md](libs/rng.md) — `rng`: deterministic addressable random streams independent of worker counts. Submodule: [addressable-streams](libs/rng/addressable-streams.md).
- [libs/security.md](libs/security.md) — `security`: secure value types, artifact/plugin trust verification. Submodule: [secrets](libs/security/secrets.md).
- [libs/event.md](libs/event.md) — `event`: implementation-neutral event envelopes and schema/type registries. Submodule: [schema-registry](libs/event/schema-registry.md).
- [libs/engine.md](libs/engine.md) — `engine`: event envelopes, deterministic sequencing, single-writer session loop. Submodules: [event-sequencer](libs/engine/event-sequencer.md), [session-runtime](libs/engine/session-runtime.md), [timers-and-queues](libs/engine/timers-and-queues.md).
- [libs/journal.md](libs/journal.md) — `journal`: append-only durable event streams, integrity, schema evolution. Submodules: [raw-recorder](libs/journal/raw-recorder.md), [schema-evolution](libs/journal/schema-evolution.md).
- [libs/replay.md](libs/replay.md) — `replay`: exact session replay and record/replay debugging over journals. Submodules: [session-replay](libs/replay/session-replay.md), [debugging](libs/replay/debugging.md).
- [libs/marketdata.md](libs/marketdata.md) — `marketdata`: tick-first normalized market facts, subscriptions, bounded views. Submodules: [events-and-normalization](libs/marketdata/events-and-normalization.md), [books-trades-quotes](libs/marketdata/books-trades-quotes.md), [bars-and-warmup](libs/marketdata/bars-and-warmup.md), [options](libs/marketdata/options.md), [subscriptions-and-quality](libs/marketdata/subscriptions-and-quality.md).
- [libs/orderbook.md](libs/orderbook.md) — `orderbook`: L1/L2/L3 reconstruction, sequence validation, replay. Submodules: [l1-l2-l3](libs/orderbook/l1-l2-l3.md), [reconstruction](libs/orderbook/reconstruction.md), [analytics-and-replay](libs/orderbook/analytics-and-replay.md).
- [libs/aggregation.md](libs/aggregation.md) — `aggregation`: generic event aggregation (time/tick/volume/dollar/imbalance/volatility bars). Submodule: [bar-families](libs/aggregation/bar-families.md).
- [libs/data-quality.md](libs/data-quality.md) — `data_quality`: live/historical validation, findings, severity policy. Submodules: [dataset-validation](libs/data-quality/dataset-validation.md), [live-feed](libs/data-quality/live-feed.md).
- [libs/instruments.md](libs/instruments.md) — `instruments`: assets, currencies, instruments, calendars, contract lifecycles. Submodules: [assets-and-currencies](libs/instruments/assets-and-currencies.md), [contracts](libs/instruments/contracts.md), [spot-perpetual-futures](libs/instruments/spot-perpetual-futures.md), [fx](libs/instruments/fx.md), [options](libs/instruments/options.md), [calendars](libs/instruments/calendars.md), [catalog-and-capabilities](libs/instruments/catalog-and-capabilities.md).
- [libs/reference-data.md](libs/reference-data.md) — `reference_data`: effective-dated catalogs, aliases, fees, curves. Submodules: [effective-dating](libs/reference-data/effective-dating.md), [symbology](libs/reference-data/symbology.md), [schedules-and-rates](libs/reference-data/schedules-and-rates.md), [corporate-actions](libs/reference-data/corporate-actions.md).
- [libs/accounting.md](libs/accounting.md) — `accounting`: authoritative multi-currency double-entry ledger. Submodules: [ledger](libs/accounting/ledger.md), [charges-and-settlement](libs/accounting/charges-and-settlement.md), [fx-conversion](libs/accounting/fx-conversion.md), [margin-and-collateral](libs/accounting/margin-and-collateral.md).
- [libs/valuation.md](libs/valuation.md) — `valuation`: centralized as-of valuation and rate/curve policy. Submodules: [service](libs/valuation/service.md), [curves](libs/valuation/curves.md).
- [libs/portfolio.md](libs/portfolio.md) — `portfolio`: positions, lots, PnL inputs, exposure aggregation. Submodules: [positions-and-lots](libs/portfolio/positions-and-lots.md), [valuation-and-exposure](libs/portfolio/valuation-and-exposure.md), [derivatives](libs/portfolio/derivatives.md), [factor-exposures](libs/portfolio/factor-exposures.md).
- [libs/portfolio-construction.md](libs/portfolio-construction.md) — `portfolio_construction`: targets, capital allocation, rebalancing, netting. Submodules: [targets-and-rebalancing](libs/portfolio-construction/targets-and-rebalancing.md), [allocation-and-netting](libs/portfolio-construction/allocation-and-netting.md).
- [libs/execution.md](libs/execution.md) — `execution`: intents, EMS/routing, execution algorithms, reconciliation. Submodules: [order-domain](libs/execution/order-domain.md), [oms](libs/execution/oms.md), [intents-and-multi-leg](libs/execution/intents-and-multi-leg.md), [algorithms](libs/execution/algorithms.md), [routing-and-capabilities](libs/execution/routing-and-capabilities.md), [reconciliation](libs/execution/reconciliation.md).
- [libs/order-management.md](libs/order-management.md) — `order_management`: venue-neutral OMS state machines and effectively-once transitions. Submodule: [idempotency](libs/order-management/idempotency.md).
- [libs/risk.md](libs/risk.md) — `risk`: pre-trade checks, hierarchical limits, runtime controls, kill switch. Submodules: [pre-trade](libs/risk/pre-trade.md), [hierarchical-limits](libs/risk/hierarchical-limits.md), [runtime-controls](libs/risk/runtime-controls.md), [independent-kill-switch](libs/risk/independent-kill-switch.md), [scenario-and-portfolio-risk](libs/risk/scenario-and-portfolio-risk.md).
- [libs/simulation.md](libs/simulation.md) — `simulation`: composes deterministic fill/latency/cost models into a SimulationEnvironment. Submodules: [execution-models](libs/simulation/execution-models.md), [margin-and-lifecycle-models](libs/simulation/margin-and-lifecycle-models.md), [paper-and-shadow](libs/simulation/paper-and-shadow.md), [dex](libs/simulation/dex.md), [chain-model](libs/simulation/chain-model.md).
- [libs/microstructure.md](libs/microstructure.md) — `microstructure`: market-mechanism simulation fidelity levels (OHLC→agent models). Submodules: [fill-and-queue](libs/microstructure/fill-and-queue.md), [impact-and-capacity](libs/microstructure/impact-and-capacity.md).
- [libs/latency.md](libs/latency.md) — `latency`: composable latency models (zero/constant/empirical/recorded replay).
- [libs/transaction-cost.md](libs/transaction-cost.md) — `transaction_cost`: cost engine and itemized cost ledger. Submodules: [models-and-ledger](libs/transaction-cost/models-and-ledger.md), [analysis-and-feedback](libs/transaction-cost/analysis-and-feedback.md).
- [libs/strategy.md](libs/strategy.md) — `strategy`: Strategy SDK, SimpleStrategy facade, contexts, lifecycle. Submodules: [advanced-api](libs/strategy/advanced-api.md), [simple-strategy](libs/strategy/simple-strategy.md), [context-and-scopes](libs/strategy/context-and-scopes.md), [portfolio-strategies](libs/strategy/portfolio-strategies.md), [runtime-modes](libs/strategy/runtime-modes.md), [state-and-reload](libs/strategy/state-and-reload.md), [parameters-annotations-ml](libs/strategy/parameters-annotations-ml.md), [watchdog](libs/strategy/watchdog.md).
- [libs/indicators.md](libs/indicators.md) — `indicators`: port of Jesse's 174-indicator surface to Rust edition 2024. Submodules: [catalog](libs/indicators/catalog.md), [kernels-and-api](libs/indicators/kernels-and-api.md), [parity](libs/indicators/parity.md).
- [libs/feature.md](libs/feature.md) — `feature`: typed feature-computation graph shared by strategies/ML/reports. Submodules: [graph-and-cache](libs/feature/graph-and-cache.md), [pipeline](libs/feature/pipeline.md).
- [libs/analytics.md](libs/analytics.md) — `analytics`: trade records, equity/performance metrics, report DTOs, charts. Submodules: [metrics](libs/analytics/metrics.md), [trades-reports-charts](libs/analytics/trades-reports-charts.md), [options](libs/analytics/options.md).
- [libs/statistics.md](libs/statistics.md) — `statistics`: defensible research validation (bootstrap, deflated Sharpe, walk-forward). Submodules: [temporal-splits](libs/statistics/temporal-splits.md), [validation-methods](libs/statistics/validation-methods.md).
- [libs/research.md](libs/research.md) — `research`: mode-neutral research use cases (backtests, benchmarks, experiments). Submodules: [backtest-and-benchmark](libs/research/backtest-and-benchmark.md), [optimization](libs/research/optimization.md), [monte-carlo](libs/research/monte-carlo.md), [significance](libs/research/significance.md), [ml](libs/research/ml.md), [candle-pipelines](libs/research/candle-pipelines.md), [worker-protocol compatibility](libs/research/worker-protocol.md).
- [libs/optimization.md](libs/optimization.md) — `optimization`: study/trial semantics, search spaces, deterministic trial identities.
- [libs/monte-carlo.md](libs/monte-carlo.md) — `monte_carlo`: scenario/sample definitions with worker-count-independent determinism.
- [libs/experiment.md](libs/experiment.md) — `experiment`: lightweight MLflow-like run metadata and lifecycle. Submodule: [reproducibility-manifest](libs/experiment/reproducibility-manifest.md).
- [libs/model-governance.md](libs/model-governance.md) — `model_governance`: model registry, approval, champion/challenger, drift, rollback.
- [libs/dataset.md](libs/dataset.md) — `dataset`: immutable dataset identity, catalogs, version lineage, queries. Submodules: [catalog-and-lineage](libs/dataset/catalog-and-lineage.md), [derived-data](libs/dataset/derived-data.md), [query](libs/dataset/query.md).
- [libs/storage.md](libs/storage.md) — `storage`: persistence ports (PostgreSQL, Parquet, DuckDB, object store). Submodules: [postgresql](libs/storage/postgresql.md), [parquet-arrow-duckdb](libs/storage/parquet-arrow-duckdb.md), [continuous-ingestion-and-compaction](libs/storage/continuous-ingestion-and-compaction.md), [journal-and-snapshots](libs/storage/journal-and-snapshots.md), [migrations-retention-export](libs/storage/migrations-retention-export.md).
- [libs/alternative-data.md](libs/alternative-data.md) — `alternative_data`: point-in-time fundamentals/macro/news/sentiment/on-chain facts.
- [libs/transport.md](libs/transport.md) — `transport`: async delivery primitives (Tokio, TLS, pools, backpressure). Submodules: [io-http-websocket](libs/transport/io-http-websocket.md), [fix](libs/transport/fix.md), [message-transport](libs/transport/message-transport.md), [rate-limit-and-reconnect](libs/transport/rate-limit-and-reconnect.md), [backpressure](libs/transport/backpressure.md).
- [libs/protocols.md](libs/protocols.md) — `protocols`: protocol framing/codecs (HTTP, WS, FIX, SBE, Protobuf, EVM RPC). Submodules: [http-websocket](libs/protocols/http-websocket.md), [fix](libs/protocols/fix.md), [binary-and-control](libs/protocols/binary-and-control.md), [evm-rpc](libs/protocols/evm-rpc.md).
- [libs/api.md](libs/api.md) — `api`: versioned transport-neutral DTOs, commands/queries. Submodules: [contracts](libs/api/contracts.md), [sessions-and-jobs](libs/api/sessions-and-jobs.md), [websocket-and-legacy](libs/api/websocket-and-legacy.md).
- [libs/auth.md](libs/auth.md) — `auth`: secret providers, credentials, identities, authorization. Submodules: [secrets-and-signers](libs/auth/secrets-and-signers.md), [control-plane-identity](libs/auth/control-plane-identity.md).
- [libs/plugin.md](libs/plugin.md) — `plugin`: versioned C ABI, SDK wrapper, manifests, trust policy. Submodules: [abi-and-sdk](libs/plugin/abi-and-sdk.md), [discovery-and-lifecycle](libs/plugin/discovery-and-lifecycle.md), [plugin-types](libs/plugin/plugin-types.md), [trust-policy](libs/plugin/trust-policy.md).
- [libs/worker.md](libs/worker.md) — `worker`: versioned research work protocol between `researchd` and `workerd`. Submodule: [protocol](libs/worker/protocol.md).
- [libs/scheduler.md](libs/scheduler.md) — `scheduler`: topology-aware scheduling and quotas for sessions/research. Submodules: [resource-manager](libs/scheduler/resource-manager.md), [affinity-and-numa](libs/scheduler/affinity-and-numa.md), [distributed-and-data-locality](libs/scheduler/distributed-and-data-locality.md).
- [libs/observability.md](libs/observability.md) — `observability`: structured logs, metrics, traces, audit, health. Submodules: [signals](libs/observability/signals.md), [health](libs/observability/health.md), [profiling](libs/observability/profiling.md).
- [libs/interop.md](libs/interop.md) — `interop`: language/data interchange at the research boundary. Submodules: [python](libs/interop/python.md), [arrow](libs/interop/arrow.md).

## adapters/ — venue/provider adapter plans

- [adapters/README.md](adapters/README.md) — Adapter family overview and boundary rules (translate external contracts into internal ports).
- [adapters/cex.md](adapters/cex.md) — Centralized exchange adapter family: shared REST/WS composition, auth, normalization.
- [adapters/cex/binance.md](adapters/cex/binance.md) — Binance spot/US/perpetuals adapter plan (history first, live certification later).
- [adapters/cex/bybit.md](adapters/cex/bybit.md) — Bybit spot and USDT/USDC perpetual adapter plan.
- [adapters/cex/coinbase.md](adapters/cex/coinbase.md) — Coinbase spot historical adapter plan and live API-family ADR requirements.
- [adapters/cex/kraken.md](adapters/cex/kraken.md) — Kraken spot and futures/perpetual adapter plan.
- [adapters/cex/kucoin.md](adapters/cex/kucoin.md) — KuCoin spot and USDT perpetual adapter plan.
- [adapters/cex/gate.md](adapters/cex/gate.md) — Gate spot and USDT perpetual adapter plan.
- [adapters/cex/bitfinex.md](adapters/cex/bitfinex.md) — Bitfinex historical import plan (live support optional/separate).
- [adapters/cex/hyperliquid.md](adapters/cex/hyperliquid.md) — Hyperliquid perpetual adapter plan with native signing boundary.
- [adapters/cex/apex.md](adapters/cex/apex.md) — Apex Omni perpetual adapter plan (replaces Python zkLink SDK blobs).
- [adapters/cex/lighter.md](adapters/cex/lighter.md) — Lighter perpetual adapter plan with audited native signer.
- [adapters/dex.md](adapters/dex.md) — DEX adapter family: blockchain/protocol adapters for quotes, swaps, lifecycle, reorgs.
- [adapters/dex/evm.md](adapters/dex/evm.md) — EVM subsystem plan: RPC, head tracking, fees, nonces, transactions, signing.
- [adapters/dex/evm/rpc.md](adapters/dex/evm/rpc.md) — EVM RPC submodule: endpoint pools, typed requests, provider cross-checks.
- [adapters/dex/evm/chain-state-and-reorg.md](adapters/dex/evm/chain-state-and-reorg.md) — Chain-state tracking and reorg detection/reversal semantics.
- [adapters/dex/evm/gas.md](adapters/dex/evm/gas.md) — Gas/fee estimation policy and bounds.
- [adapters/dex/evm/nonce.md](adapters/dex/evm/nonce.md) — Durable per-signer nonce coordinator.
- [adapters/dex/evm/signer.md](adapters/dex/evm/signer.md) — Signer integration: policy validation before signing, no private-key storage.
- [adapters/dex/evm/transactions.md](adapters/dex/evm/transactions.md) — Transaction lifecycle: construction, broadcast, replacement, finality, reorg.
- [adapters/dex/amm-and-aggregators.md](adapters/dex/amm-and-aggregators.md) — AMM/aggregator protocol ports and quote validation.
- [adapters/dex/protocols/uniswap-v2.md](adapters/dex/protocols/uniswap-v2.md) — Constant-product AMM protocol plan.
- [adapters/dex/protocols/uniswap-v3.md](adapters/dex/protocols/uniswap-v3.md) — Concentrated-liquidity AMM protocol plan.
- [adapters/dex/protocols/curve.md](adapters/dex/protocols/curve.md) — Curve-like stable-swap protocol plan (future family).
- [adapters/dex/protocols/aggregators.md](adapters/dex/protocols/aggregators.md) — DEX aggregator normalization and allowlist validation.
- [adapters/fx.md](adapters/fx.md) — FX adapter family: calendars, pips/lots, rollover, multi-currency ledger.
- [adapters/fx/quickfix-broker.md](adapters/fx/quickfix-broker.md) — QuickFIX broker adapter plan (counterparty dictionaries → facts).
- [adapters/marketdata.md](adapters/marketdata.md) — Historical/external market-data provider family (candles → immutable Parquet).
- [adapters/marketdata/exchange-importers.md](adapters/marketdata/exchange-importers.md) — Exchange historical candle importers for all ten venues.
- [adapters/marketdata/massive.md](adapters/marketdata/massive.md) — Massive (stocks/FX/indices/futures) data-provider adapter plan.
- [adapters/marketdata/custom-files.md](adapters/marketdata/custom-files.md) — Custom CSV/Parquet file import adapter with mapping schema.
- [adapters/alternative-data.md](adapters/alternative-data.md) — Fundamental/macro/news/sentiment/borrow/on-chain provider adapter plan.
- [adapters/notifications.md](adapters/notifications.md) — Notification port and Telegram/Discord/Slack/webhook adapters.

## sidecars/ — Python sidecar plans

- [sidecars/README.md](sidecars/README.md) — Sidecar policy: temporary Python processes for capabilities without native parity.
- [sidecars/mcpd.md](sidecars/mcpd.md) — `mcpd`: MCP SDK sidecar preserving Jesse's MCP tools/resources.
- [sidecars/optunad.md](sidecars/optunad.md) — `optunad`: Optuna study/trial orchestration sidecar.
- [sidecars/ml-trainer.md](sidecars/ml-trainer.md) — ML trainer sidecar for sklearn-style training with ONNX outputs.

## tests/ — test architecture plans

- [tests/README.md](tests/README.md) — Test architecture overview: unit/integration/parity/property/fuzz/recovery tiers.
- [tests/unit.md](tests/unit.md) — Unit test package plan (Rust built-in tests, colocated per library).
- [tests/integration.md](tests/integration.md) — Integration test plan across real boundaries (PostgreSQL, protocols, plugins).
- [tests/parity.md](tests/parity.md) — Python-vs-Rust behavioral parity golden corpus plan.
- [tests/mode-parity.md](tests/mode-parity.md) — Cross-mode parity: canonical/accelerated/paper/shadow/live-record replay.
- [tests/property.md](tests/property.md) — Property/invariant test plan (order transitions, ledger balance, quantity conservation).
- [tests/state-machine-models.md](tests/state-machine-models.md) — Normative transition tables generating model-based tests.
- [tests/statistical-validation.md](tests/statistical-validation.md) — Statistical-method and leakage/purging validation tests.
- [tests/data-platform-and-point-in-time.md](tests/data-platform-and-point-in-time.md) — Bitemporal alternative-data and leakage test plan.
- [tests/scenario-risk-and-model-governance.md](tests/scenario-risk-and-model-governance.md) — Ex-ante risk model and model-governance validation tests.
- [tests/portfolio-and-execution.md](tests/portfolio-and-execution.md) — Portfolio construction, netting, and execution-algorithm test plan.
- [tests/recovery-chaos.md](tests/recovery-chaos.md) — Recovery/chaos injection tests (crashes, faults, failover).
- [tests/fuzz-security.md](tests/fuzz-security.md) — cargo-fuzz/libFuzzer targets for protocols, parsers, deserializers, plugin ABI.
- [tests/frontend-and-operator-workflows.md](tests/frontend-and-operator-workflows.md) — Frontend/API contract and browser workflow tests.
- [tests/end-to-end.md](tests/end-to-end.md) — End-to-end user-workflow tests over packaged apps and sidecars.
- [tests/fixtures.md](tests/fixtures.md) — Fixture/golden-data management: manifests, checksums, lineage.

## tools/ and benchmarks/

- [tools/PLAN.md](tools/PLAN.md) — Developer/migration tools inventory (validation, inspection, fixture extraction, migration).
- [tools/batch-cli.md](tools/batch-cli.md) — Noninteractive batch CLI contracts with versioned machine output.
- [tools/profiling.md](tools/profiling.md) — Profiling tool workflows (Tracy, perf, BPF, FlameGraph) with safety limits.
- [benchmarks/PLAN.md](benchmarks/PLAN.md) — Benchmark harness plan (Criterion + application harness) and evidence requirements.

## .superpowers/ — SDD session records (planning snapshot)

- [.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/progress.md](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/progress.md) — SDD ledger for the executable-oracle/native-foundation branch with naming rulings.
- [.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/review-package.md](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/review-package.md) — Whole-change self-review package for the working tree.
- [.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-1-brief.md](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-1-brief.md) — Task 1 brief (same plan header; task-specific section). Parallel briefs: [task-2](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-2-brief.md), [task-3](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-3-brief.md), [task-4](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-4-brief.md), [task-5](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-5-brief.md), [task-6](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-6-brief.md), [task-7](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/task-7-brief.md).
- `.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/` — Snapshot of the pre-rename planning docs, superseded by the top-level documents: [README](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/README.md), [implementation-gap-matrix](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/architecture/implementation-gap-matrix.md), [implementation-readiness](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/architecture/implementation-readiness.md), [package-manifest](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/architecture/package-manifest.md), [delivery README](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/delivery/README.md), [first-vertical-slice](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/delivery/first-vertical-slice.md), [governance](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/delivery/governance.md), [migration](.superpowers/sdd/2026-12-12-executable-oracle-native-foundation/pre-naming-correction/delivery/migration.md).

## Excluded from this index

- `build/`, `target/`, and nested generated dependency directories — Generated artifacts and third-party documentation are not project documents.

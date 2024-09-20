# Dependency-grouped implementation order

## Authority and purpose

This is the concrete implementation sequence for the planning baseline. `delivery/migration.md` retains the program-level 16-phase view; this document refines it into ordered implementation units. `architecture/package-manifest.md` assigns package ownership, and `architecture/implementation-gap-matrix.md` tracks requirement coverage.

An implementation unit is a promotable vertical changeset, not a request to finish an entire library in isolation. Implement the listed packages, schemas, fixtures, tests, telemetry and user/operator documentation together. A package can appear in multiple units when it gains a new support level; earlier contracts remain functional.

## Sequencing rules

1. Complete units in numeric order on the critical path. A later unit may begin only when its stated prerequisites and shared contracts are stable.
2. Parallel work is allowed in separate packages against frozen schemas and ADRs. Integration, support-level promotion and release evidence still follow this order.
3. Do not merge isolated stubs and call a unit complete. Every unit ends with an executable scenario and its negative/failure cases.
4. A change to a shared value, event, state-machine or persistence schema includes all directly affected owners and compatibility fixtures in the same work package.
5. Implement reference/scalar/canonical behavior before optimized behavior. Benchmarks and correctness fingerprints precede every performance specialization.
6. Historical, public-feed, private-read-only, paper/shadow, testnet/demo and mainnet-live support are separate gates. No adapter inherits certification from another adapter or product.
7. Mainnet order transmission requires explicit human authorization, strict capital limits, withdrawal-disabled credentials, independent kill switch, recovery/reconciliation evidence and rollback.
8. Tests, benchmarks, schemas, threat/failure analysis, runbooks and migration notes are deliverables of the unit that introduces the behavior.

## Critical path at a glance

`IP-00 → IP-01 → IP-02 → IP-03 → IP-04 → IP-05 → IP-06 → IP-07 → IP-08 → IP-09 → IP-10 → IP-11`

This produces a recoverable canonical backtester and an early real-feed/paper/shadow/testnet venue slice before broad research or asset expansion.

The main expansion order is:

`IP-12 indicators/features → IP-13 realistic books/execution → IP-14 conditional accelerated replay → IP-15 local research platform → IP-16 advanced portfolio/scenario risk → IP-17 data platform/distribution → IP-18 ML/model governance → IP-19 full control plane/frontend → IP-20 first live certification → IP-21 second venue → IP-22 FX → IP-23 options → IP-24 DEX → IP-25 mature scale/asset extensions`

## Milestone A — executable baseline and exact foundations

### IP-00 — Freeze the behavioral oracle and fixture supply chain

**Implement together**

- Jesse commit/dependency reconfirmation and source-file coverage inventory.
- One tiny strategy, candle/custom-data fixture, instrument/catalog snapshot and immutable input manifest.
- Expected orders, fills, positions, balances, fees, PnL, metrics, annotations and known compatibility exceptions.
- Fixture generator/extractor, checksums, licenses, versioning and `tests/fixtures` / `tests/parity` harness.
- Initial `COMPATIBILITY.md`, `BEHAVIOR.md` and reproducibility descriptor format.

**Depends on:** the accepted planning baseline.

**Exit gate:** the pinned Python oracle produces the reviewed fixture repeatedly, expected outputs are frozen, and regeneration produces no unexplained diff.

### IP-01 — Build system, CI and developer control surface

**Implement together**

- Root Cargo workspace, pinned toolchain and lockfile, rustfmt, Clippy with warnings denied, sanitizer/fuzz/coverage/benchmark jobs, and external Cargo consumer checks.
- `cmake/PLAN.md`, `delivery/build-and-developer-experience.md`, `delivery/dependencies.md` and `delivery/ci.md` required tooling.
- Minimal `libs/core` error/result and build-version records, `libs/observability` startup/logging contracts, and `apps/jesse` version/doctor/config-command skeleton.
- Rust built-in tests and trait-based test doubles, benchmark harness, dependency-graph check, SBOM/license/provenance jobs and baseline artifact storage.

**Depends on:** IP-00 fixture identity so CI can attach oracle/baseline metadata.

**Exit gate:** a clean locked checkout configures, builds, tests, installs and runs `jesse doctor` on the supported compiler/OS matrix; CI publishes its evidence.

### IP-02 — Exact values, clocks, RNG and canonical public schemas

**Implement together**

- `libs/core`: strong IDs, errors/cancellation, exact-domain ownership, typed configuration/provenance/digests, canonical encoding and bounded memory primitives.
- `libs/time`: four timestamp domains, real/simulated/monotonic clocks, calendar conversion primitives and explicit uncertainty.
- `libs/numeric`: checked scaled arithmetic, wider intermediates, rounding/overflow and initial statistics/DSP reference kernels.
- `libs/rng`: addressable streams, frozen transforms and cross-language vectors.
- `libs/simd`: scalar reference and CPU-detection/dispatch policy only; no unnecessary vector kernels yet.
- `libs/security`: redacting secret values and artifact-hash/signature primitives needed by public artifacts.
- `libs/event`: base envelopes, source/watermark/heartbeat metadata, schema registry and facts/commands/effects/observations taxonomy.
- Foundational schemas from `architecture/schema-artifact-catalog.md`, compatibility corpus and fuzz targets.

**Depends on:** IP-01 build/test infrastructure.

**Exit gate:** exact arithmetic agrees with arbitrary-precision references; time/RNG/config/schema vectors pass across compilers and CPU paths; all canonical digests are stable.

### IP-03 — Reference data, instruments and multi-currency ledger vertical

**Implement together**

- `libs/reference_data`: permanent IDs, effective-dated catalogs, symbology, calendars, fee/margin/collateral schedules and initial rate interfaces.
- `libs/instruments`: assets/currencies, spot/perpetual/dated-future behavior, linear/inverse contract policies, capabilities and dormant validated FX/option specifications.
- `libs/accounting`: chart of accounts, balanced transactions/postings, balances, reservations, reversals, basic fees/funding/interest/settlement and FX conversion graph.
- Catalog, instrument, ledger and reservation schemas plus posting templates and golden ledgers.
- `tests/unit`, `tests/property` and `tests/integration` for catalog/as-of/ledger interactions.

**Depends on:** IP-02 exact values, time, IDs and schemas.

**Exit gate:** spot/perpetual/future representative postings balance per asset, reservations conserve value, corrections reverse exactly, historical catalog lookup is point-in-time safe and replay rebuilds identical balances.

## Milestone B — canonical trading product

### IP-04 — Watermark-driven canonical engine and durable event stream

**Implement together**

- `libs/engine`: sequencer, watermark closure, dispatch stages, session lifecycle/writer, real/simulated scheduling, timers, bounded queues, observer snapshots and shutdown.
- `libs/journal`: envelopes, segments/indexes, checksums, durability classes, rotation/torn-tail recovery and schema evolution.
- `libs/storage`: filesystem journal/atomic snapshot byte adapters required by the engine; no PostgreSQL dependency.
- Source/watermark/timer/session/journal schemas, state fingerprints and the first replay reader.
- Event/timer/queue/recovery tests and strict/low-latency durability crash points.

**Depends on:** IP-02 event/time/RNG contracts and IP-03 domain identities used in envelopes.

**Exit gate:** idle, heartbeat, skewed and timed-out sources close documented boundaries; one event file produces byte-identical state/journal fingerprints; queue saturation and torn tails follow policy.

### IP-05 — Immutable historical data and market-state vertical

**Implement together**

- `libs/marketdata`: normalized trade/quote/book/bar facts, subscriptions, forming/completed bars, warmup and bounded market views.
- `libs/orderbook`: initial L1/L2 reconstruction, sequence gaps and snapshot/delta recovery; full L3 is deferred to IP-13.
- `libs/aggregation`: time bars and generic aggregator contracts needed by the fixture; other bar-family contracts remain versioned extensions.
- `libs/data_quality`: live/historical rules and quality reports.
- `libs/dataset`: immutable versions, catalog, lineage, quality gates and query contracts, including reserved alternative-data revision/availability fields.
- `libs/storage`: Arrow/Parquet schemas/readers, DuckDB Rust bindings adapter and SoA conversion.
- `adapters/marketdata/custom-files` and one selected historical importer with shared half-open-range/cursor contracts.
- Atomic staged dataset publication; physical compaction remains IP-17.

**Depends on:** IP-03 instruments/catalogs and IP-04 event/watermark contracts.

**Exit gate:** the tiny fixture and sparse/gapped/DST datasets replay without look-ahead; book gaps recover correctly; dataset hashes, quality and batch/stream/restart bar parity pass.

### IP-06 — Exact trading-state vertical: targets through simulated settlement

**Implement together**

- `libs/execution`: CLOB intents, order/fill domain, routing/capability negotiation, venue ports and basic EMS.
- `libs/order_management`: full logical order/revision state machine, dedup, idempotency and effectively-once transition/accounting emission.
- `libs/portfolio_construction`: basic pass-through targets, single-account capital allocation, deterministic netting, self-trade prevention, shared reservations and exact virtual attribution. Advanced optimizers are IP-16.
- `libs/portfolio`: positions/lots, increases/reductions/flips, realized-PnL inputs and exposures.
- `libs/valuation`: last/mid/mark/index policy, common as-of boundary and conversion provenance.
- `libs/risk`: strategy admission, final account pre-trade checks, hierarchical actual limits, margin/liquidation controls and scenario extension ports.
- `libs/microstructure`, `libs/latency`, `libs/transaction_cost`: LegacyOHLCV1/minimal fixture model, zero/constant latency and itemized basic costs.
- `libs/simulation`: execution, fee/funding, cross/isolated margin, liquidation and lifecycle composition.
- All associated schemas, transition tables, ledgers, properties and spot/perpetual parity fixtures.

**Depends on:** IP-03 ledger, IP-04 dispatch and IP-05 market state.

**Exit gate:** a market event can deterministically produce target/intent → allocation/netting → risk → OMS → simulated fill → position → ledger → valuation; duplicate/raced events cannot double-post or double-spend.

### IP-07 — Strategy SDK, compatibility facade and stable plugin boundary

**Implement together**

- `libs/strategy`: advanced callbacks, controlled context/scopes, parameters, subscriptions, timers, annotations, model/feature ports, `SimpleStrategy`, lifecycle and state writer/reader.
- In-process runtime first; isolated strategy transport follows after the worker protocol but callback containment/watchdog contracts are implemented now.
- `libs/plugin`: C ABI, Rust RAII SDK, manifest/discovery/trust, lifecycle and compiled compatibility fixture plugins for strategy/indicator/venue ports.
- Strategy/plugin/config/state schemas, usability example and representative Jesse test strategies.

**Depends on:** IP-06 complete command/query surface.

**Exit gate:** the tiny strategy runs through advanced and compatibility APIs without mutable globals; old/new ABI fixtures negotiate correctly; strategy crash/error behavior and state round trips are explicit.

### IP-08 — Canonical backtest, reports, experiments and scriptable CLI

**Implement together**

- `libs/analytics`: completed trades, metrics, equity/drawdown, chart data and exports.
- `libs/experiment`: run/artifact metadata and complete reproducibility manifests.
- `libs/research`: canonical backtest and benchmark-matrix use cases.
- `apps/jesse`: data validate/query, backtest run, replay inspect, benchmark and machine-readable output using public application services.
- Minimal `libs/api` transport-neutral backtest/job/result DTOs; no full `apid` yet.
- Reference benchmark/capacity report and canonical result fingerprints.

**Depends on:** IP-05 datasets, IP-06 simulation and IP-07 strategies.

**Exit gate:** a clean CLI invocation reproduces the accepted Jesse result or reviewed correction, emits a complete manifest/report and records baseline throughput, tail latency, memory and allocations.

### IP-09 — Full restart, exact replay and recovery evidence

**Implement together**

- `libs/replay`: exact session replay, seek/snapshot, first-divergence and redacted forensic bundles.
- Journal/snapshot completion for OMS dedup, allocation/netting, strategy, portfolio, ledger, risk, timers, watermarks and RNG cursors.
- Strict/low-latency durability profiles, snapshot/restore migration fixtures and corruption tooling.
- `tests/recovery-chaos`, forced termination at every durability/send/fill/ledger/snapshot boundary and repeated reconciliation-ready recovery.
- Initial operator recovery/replay runbooks.

**Depends on:** IP-04 through IP-08 complete state ownership.

**Exit gate:** knowable recovered state matches uninterrupted reference; ambiguous outcomes remain blocked/explicit; old schema fixtures restore; repeated recovery is idempotent.

**Milestone B release:** a usable, recoverable canonical backtest product with scriptable reproducible output. This is the first internal product checkpoint.

## Milestone C — early real venue integration

### IP-10 — Public venue feed, recording and paper-market composition

**Implement together**

- `libs/protocols`: bounded HTTP/WebSocket/JSON and selected binary codecs required by one venue.
- `libs/transport`: Tokio/reqwest/tokio-tungstenite/TLS, deadlines/cancellation, rate limits, reconnect, backpressure and health.
- `libs/auth`: venue credential references and read-only public/private preparation; no DEX keys.
- One selected `adapters/cex/<venue>` catalog/public-feed implementation with frozen official protocol notes and captured payloads.
- `apps/recorderd`, raw/normalized correlation and live data quality/time synchronization.
- `apps/traderd` real-feed composition with simulated venue and minimal health/control API DTOs.

**Depends on:** IP-05 market state and IP-09 recoverable canonical composition.

**Exit gate:** captured and live public feeds reconstruct/replay exactly; reconnect/gap/stale/clock/backpressure policies pass soak; recording produces usable calibrated datasets.

### IP-11 — Private account facts, paper/shadow, reconciliation and testnet lifecycle

**Implement together**

- Selected venue private read-only account/order/fill/balance/position streams and history cursors.
- `libs/execution/reconciliation`, `libs/risk/runtime-controls`, independent kill switch and account-health gating.
- `libs/simulation/paper-and-shadow`, hypothetical state, A/B shadow comparisons and no-transmit composition proof.
- Venue order commands and sandbox/testnet/demo lifecycle where meaningful, including ambiguous-submit handling; mainnet remains disabled.
- `apps/traderd`, minimal `apps/apid`, `apps/dashboard` health/reconciliation views, CLI live controls and notification adapter.
- `architecture/simulation-calibration` capture pipeline and initial paper/shadow/runbook evidence.

**Depends on:** IP-06 OMS/risk, IP-09 recovery and IP-10 transport/public feed.

**Exit gate:** sustained paper/shadow has no transmission-capable production port; reconnect/restart reconciles safely; testnet/demo order facts exercise the same OMS; kill/reconcile/rollback drills pass. Mainnet authorization remains a separate later gate.

## Milestone D — quantitative and research expansion

### IP-12 — Feature graph and complete indicator migration

**Implement together**

- `libs/feature`: typed DAG, deduplication, incremental/batch execution, checkpoints, caching and leakage controls.
- `libs/indicators`: all cataloged Python/Rust indicators, batch/stream APIs and registry metadata.
- `libs/numeric` remaining migrated SciPy/statsmodels kernels and `libs/simd` measured vector specializations.
- `libs/interop/arrow` internal column mappings needed by features; public Python bindings remain IP-18.
- Golden vectors, batch/stream/restart parity, cache invalidation and representative benchmarks.

**Depends on:** IP-05 data, IP-08 reporting and IP-02 numerical policy. It may run in parallel with IP-10/IP-11 after those contracts freeze.

**Exit gate:** every catalog item has implementation, docs, numerical vectors and benchmarks; scalar/SIMD and batch/stream paths meet their tolerance contracts.

### IP-13 — Higher-fidelity books, calibrated execution and execution algorithms

**Implement together**

- Full `libs/orderbook` L3/analytics/replay and `libs/microstructure` trade/L2/L3/impact/capacity models.
- Empirical `libs/latency`, complete `libs/transaction_cost` and TCA/routing-feedback artifacts.
- `libs/simulation` calibrated fidelity selection, sensitivity output and lifecycle interaction.
- `libs/execution/algorithms`: initial TWAP/VWAP/participation, shortfall, iceberg, pegged, market-making, multi-leg and deterministic/smart routing policies as justified by evidence.
- Calibration/sensitivity fixtures, crash-safe algorithm snapshots and real-execution comparisons.

**Depends on:** IP-10/IP-11 captured real behavior, IP-06 OMS and IP-12 reusable features where consumed.

**Exit gate:** out-of-sample realism reports and sensitivity ranges are published; algorithm schedules/races/restarts pass; no routing artifact activates without versioned approval.

### IP-14 — Conditional accelerated replay

**Implement together if adopted**

- Accelerated replay implementation, workload/strategy eligibility analyzer, optimization flags, canonical fallback and drift diagnostics.
- Column batches, inert-span skipping, cached features and vector kernels selected by measured workloads.
- Differential state/callback/intent/allocation/OMS/ledger/report fingerprints across batches, workers and CPU paths.

**Depends on:** IP-08 canonical baseline and IP-12/IP-13 workloads that expose a measured need. It must precede large-scale optimization only when canonical throughput cannot meet the approved objective.

**Exit gate:** each optimization proves exact-field and tolerance-field equivalence and has a disable switch. If deferred, record that canonical capacity is sufficient and continue to IP-15 without creating a second engine.

### IP-15 — Local research workers and complete research workflows

**Implement together**

- `libs/worker`, local `libs/scheduler`, `apps/researchd` and `apps/workerd` with leases, quotas, heartbeats, checkpoints, cancellation and orphan recovery.
- `libs/optimization`, `libs/monte_carlo`, `libs/statistics`, research candle pipelines/significance/benchmark matrices and expanded experiments.
- `sidecars/optunad` and its versioned study/trial protocol.
- Isolated strategy/research execution and deterministic worker-count/run-order tests.
- Local process resource manager and result/artifact storage; remote placement is IP-17.

**Depends on:** IP-08 canonical jobs, IP-09 recovery and IP-12 features; accelerated replay only if IP-14 was adopted.

**Exit gate:** backtest/optimization/Monte Carlo/significance workflows survive worker/coordinator failure and produce deterministic manifest-based results independent of scheduling.

### IP-16 — Advanced portfolio construction and ex-ante scenario risk

**Implement together**

- `libs/portfolio_construction` target weights/positions, rebalancing, capital transfers, optimizer plugins, constraints, turnover/costs and advanced mandate/tax policies.
- `libs/risk/scenario-and-portfolio-risk`: covariance/factor models, historical/parametric/Monte Carlo VaR and expected shortfall, historical/hypothetical/reverse stress and pre-trade projections.
- Integration with hierarchical limits, reservations, netting, research workers and portfolio reports.
- Independent optimizer/risk references, non-convergence/stale-input policies and scenario fixtures.

**Depends on:** IP-06 actual portfolio/risk, IP-13 costs/capacity and IP-15 statistics/workers.

**Exit gate:** target/current/projected/post-risk portfolios reconcile; exact attribution/reservations remain conserved; scenario methods match independent references and activate the correct limits.

### IP-17 — Alternative data, high-rate data platform and distributed research

**Implement together as three coordinated tracks**

1. `libs/alternative_data` and `adapters/alternative-data`: bitemporal observations, revisions, entity mapping, provider certification and leakage-safe features.
2. `libs/storage/continuous-ingestion-and-compaction`: atomic publication, small-file compaction, physical manifests, hot/cold object storage and restore.
3. `libs/scheduler/distributed-and-data-locality`: remote workers, immutable artifact caches, locality-aware placement, preemptible capacity and topology-independent outputs.

These tracks share dataset/catalog/worker schemas and integration fixtures but can be developed by separate owners after IP-15.

**Depends on:** IP-05 dataset contracts, IP-11 recorder scale evidence, IP-12 feature graph and IP-15 local workers.

**Exit gate:** revised/backfilled data cannot leak; compaction preserves semantic identity under faults; local/remote/cache/preemption runs return identical semantic fingerprints within resource budgets.

### IP-18 — Python/Arrow interoperability, ML and model governance

**Implement together**

- Public `libs/interop` Python SDK and zero-copy Arrow ownership/lifetime/copy-budget implementation.
- `libs/research/ml`, `sidecars/ml-trainer`, ONNX validation/inference and preprocessing/feature-schema compatibility.
- `libs/model_governance`: signed immutable registry, approval, champion/challenger, shadow/canary, feature/prediction/outcome drift, fallback, rollback and retirement.
- Research/operator APIs and audit evidence for model transitions.

**Depends on:** IP-12 features, IP-15 workers/experiments and IP-17 when alternative/distributed inputs are used. Generic sklearn/ONNX workflows may start after IP-15 without waiting for all alternative-data providers.

**Exit gate:** notebook/native parity passes; model inference matches trainer output; signed approval and rollback are enforced; drift invokes declared risk/fallback behavior without silently replacing artifacts.

## Milestone E — complete operator product and live promotion

### IP-19 — Full control plane, persistence, legacy compatibility and frontend

**Implement together**

- `libs/storage` PostgreSQL repositories/migrations/retention, operational query projections and legacy data importers.
- Full `libs/auth`, `libs/api`, `apps/apid`, REST/WS v1/v2, downloads, cursor recovery, RBAC and guarded test endpoints.
- `apps/dashboard`: order/algorithm blotter, targets/portfolio/scenario risk, reconciliation, lineage, experiments, model/plugin deployment and record/replay workspaces.
- Full `apps/jesse` command parity, notification adapters and `sidecars/mcpd` over authenticated APIs.
- Browser/operator E2E, legacy contracts, service-outage isolation and migration/rollback rehearsals.

**Depends on:** the public application commands and resource contracts produced through IP-08 through IP-18. Read-only frontend prototypes may start earlier but are not promoted before their backing workflows exist.

**Exit gate:** CLI/API/UI/MCP invoke equivalent commands; legacy migration reconciles; slow clients and API/dashboard/database outages cannot corrupt or stop the data plane.

### IP-20 — First production live-adapter certification and HA/DR

**Implement together**

- Selected venue mainnet transmission enablement behind typed production policy, final capability/region/account validation and operational endpoint configuration.
- Full `architecture/high-availability-and-disaster-recovery` support required by the deployment: externally fenced single-active ownership, backup/restore, RTO/RPO, host/site drills and capital-safe reactivation.
- Release packaging, signed artifacts/SBOM, operational dashboards/alerts/runbooks and rollback.
- Sandbox/testnet/demo repeat, human-approved limited mainnet canary, sustained reconciliation and soak.

**Depends on:** IP-11 lifecycle evidence, IP-13 calibrated execution where used, IP-19 operator product and all Tier 0/1 release evidence.

**Exit gate:** no duplicate logical order/posting through chaos/failover; RTO/RPO and unresolved-exposure limits are met; canary remains within approved capital/risk limits and can be rolled back safely.

### IP-21 — Second venue abstraction check, then remaining CEX adapters

**Implement together per venue**

- Second venue historical/public/private/paper/shadow/testnet/live sequence, extracting shared components only after contract evidence.
- Re-run core semantics, allocation/risk/OMS/replay/recovery and operational certification against both venues.
- Then implement remaining CEX/product adapters one at a time with independent support levels; broaden calibration and A/B drift evidence.

**Depends on:** IP-20 first live certification.

**Exit gate:** the second venue proves capability boundaries without venue-name leakage. Each later venue earns its own historical/market-data/paper/live status and runbook.

## Milestone F — asset-class and mature-scale expansion

### IP-22 — FX pilot

**Implement together**

- FX instruments, calendars/value dates, pip/lot and rollover/triple-swap accounting.
- Multi-currency collateral/conversion/scenarios, RFQ/FIX capabilities and simulation.
- `libs/protocols/fix`, `libs/transport/fix`, `adapters/fx/quickfix-broker` and one selected broker/provider through simulator/demo/paper/shadow/live gates.

**Depends on:** IP-20 mature CEX accounting/OMS/recovery and IP-21 multi-venue abstraction where cross-venue routing is used.

**Exit gate:** EUR/USD, USD/JPY, EUR/GBP and AUD/NZD lifecycle ledgers, calendars, rollover, scenarios and counterparty reconciliation pass.

### IP-23 — Options and multi-leg derivatives pilot

**Implement together**

- Option instruments/chains/market data, volatility surfaces/curves, QuantLib adapter, pricing/Greeks and quality.
- Expiry/exercise/assignment/cash/physical settlement and margin/liquidation models.
- Multi-leg portfolio construction/execution, partial-leg hedge/unwind, Greeks/scenario risk and one selected venue adapter.

**Depends on:** IP-16 scenario risk, IP-13 multi-leg execution and IP-20 live recovery.

**Exit gate:** independent pricing/Greek/lifecycle references, exact ledgers, partial-leg recovery, stress risk and venue certification pass.

### IP-24 — EVM DEX pilot

**Implement together**

- EVM RPC/provider quorum, block/head/finality/reorg state, nonce coordinator, gas, transaction lifecycle and isolated signers.
- Chain/AMM simulation and one selected protocol/aggregator with exact integer math, route/calldata validation and allowlists.
- DEX accounting/reversals, gas/MEV/slippage/scenario risk, fork/testnet/shadow/limited-live certification and runbooks.

**Depends on:** IP-20 production security/recovery and IP-16 scenario risk. Options are not a prerequisite unless DEX derivatives are included.

**Exit gate:** nonce/finality/reorg/revert/recovery and malicious RPC/calldata tests pass; exact token/gas ledgers reconcile and signer isolation remains intact.

### IP-25 — Mature scale, full asset coverage and optional colocated HFT

**Implement only as separately approved extensions**

- Distributed-cluster autoscheduling, advanced agent/impact models, hot strategy reload, optional GPU/Aeron and topology specialization.
- Full equities/corporate actions/borrow/auctions/halts, fixed income/rates, non-EVM chains, exotic products and additional mechanisms according to `architecture/asset-class-rollout.md`.
- `architecture/low-latency-live`: PGO/post-link, huge pages, CPU/IRQ/NUMA, PTP/NIC timestamping and kernel-bypass evaluation.
- Active-standby/site automation beyond the required IP-20 baseline, with stronger fencing and restore evidence.

**Depends on:** measured demand and the relevant IP-20 through IP-24 production domain.

**Exit gate:** each extension has its own ADR, support matrix, reference/calibration evidence, capacity/SLO results, security/operations review and portable rollback. No extension is implied complete by an existing tagged type.

## Parallel-work map

| Work | Earliest start | Integration/promotion point |
| --- | --- | --- |
| CI, security, schemas, docs, benchmark tooling | IP-01 | Continuous; each owning unit supplies evidence |
| Indicator migration | After IP-08 against frozen market/feature contracts | IP-12 |
| Captured/public venue adapter | After IP-08; no recovery promotion before IP-09 | IP-10/IP-11 |
| Read-only frontend prototypes | After relevant API DTOs are frozen | IP-11 for health; IP-19 for full workflows |
| Alternative-data provider work | After IP-05 dataset/revision contracts | IP-17 |
| Generic ML training/inference | After IP-12 and IP-15 | IP-18 |
| Distributed research | After local worker determinism in IP-15 | IP-17 |
| FX/options/DEX exploratory protocol research | Any time as disposable research/ADR input | Implementation only in IP-22/IP-23/IP-24 |
| Accelerated replay research | After canonical benchmark IP-08 | Promotion only at IP-14 |

Parallel branches must not edit the same canonical schema or public contract independently. Contract changes return to the earliest affected implementation unit and rerun all downstream parity/recovery gates.

## Phase cross-reference

| Implementation units | Migration phase |
| --- | ---: |
| IP-00 | 0 |
| IP-01–IP-02 | 1 |
| IP-03 | 2 |
| IP-04 | 3 |
| IP-05 | 4 |
| IP-06 | 5 |
| IP-07 | 6 |
| IP-08–IP-11 | 7 |
| IP-12–IP-14 | 8, with calibrated execution continuing into phase 12 |
| IP-15–IP-18 | 9 |
| IP-19 | 10 |
| IP-20 | 11 |
| IP-21 | 11–12 |
| IP-22 | 13 |
| IP-23 | 14 |
| IP-24 | 15 |
| IP-25 | P2/mature extensions |

## Progress tracking

For each unit record owner, branch/changeset, schema/ADR versions, completed packages, executable gate evidence, benchmark/calibration artifacts, open issues and support-level change. A unit is either `Not started`, `In progress`, `Blocked`, `Gate evidence ready` or `Promoted`. `Gate evidence ready` requires owner review before `Promoted`; source presence alone is insufficient.

## Current execution status

- **IP-00 — Gate evidence ready:** the pinned real oracle generated the reviewed tiny fixture and two consecutive verifications returned identical hashes without changing fixture bytes; owner review remains open.
- **IP-01 — In progress:** the Rust workspace, CLI, bootstrap, locked dependencies, CI definition, and external Cargo consumer are implemented; new remote CI evidence and owner review remain open.
- **IP-02 — In progress:** exact-value, time, RNG, scalar-SIMD, security, event, foundational-schema, and compatibility code is ported to Rust with local tests and vectors; new remote sanitizer/fuzz/matrix evidence and owner review remain open.

- **IP-03 — Gate evidence ready:** the catalog, instrument contracts, ledger and FX conversion packages pass the historical spot, perpetual and inverse-future exit scenarios. The local verification record is in [IP-03 evidence](evidence/ip-03.md). Remote CI and owner review remain open.

Detailed local evidence and blocker identities live in `delivery/evidence/ip-00.md`, `delivery/evidence/ip-00-ip-01.md` and `delivery/evidence/ip-02.md`. No unit is marked `Promoted` by source presence or local tests alone.

### Local continuation, 2026-12-26

- **IP-00.** `python3 tools/cipher_oracle.py check --output tests/fixtures/legacy/test_on_close_position/v1` checks the frozen manifest metadata, exact file set, configuration bytes and artifact hashes offline. The separate `verify` command also checks the pinned runtime and declared dependency versions and reruns the reference. The real replay reproduced the reviewed result.
- **IP-01.** The installed release CLI passed `doctor --output json`. The startup TOML validator and its input contract are documented in `apps/cipher.md`. The native CI job now checks the oracle fixture and installed CLI, and the benchmark job runs timed samples to produce its upload. On the local macOS host all five benchmark functions ran, the external Cargo consumer passed, and the locked graph produced the four dependency evidence files.
- **IP-02.** The Rust event registry validates field identities and checks adjacent schema versions on insertion, including versions inserted out of order. Tests cover ambiguous identities, newly mandatory fields, and failed admission without consuming capacity.

The locked workspace suite passed 43 tests, Python tooling passed 35, and workspace formatting and Clippy passed. Remote Rust CI and owner review remain open.

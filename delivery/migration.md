# Phased migration and implementation plan

## Delivery rule

Follow `delivery/implementation-order.md` for the authoritative ordered units, grouped packages, prerequisites, parallel tracks and promotion gates. Follow `delivery/first-vertical-slice.md` for the initial implementation work packages. The phases below govern the broader program and are cross-referenced to implementation units in that document. A thin external-venue track starts during the canonical slice so protocol, account and realism risks appear before broad migration. Real order transmission remains separately gated.

## Phase gates

0. Reconfirm the exact Jesse commit, features, APIs, numerical behavior, known bugs, fixtures and golden outputs. Establish canonical schemas/artifact owners and executable fixture manifests.
1. Establish Cargo/Cargo/CI/style/static analysis, foundational schemas, core IDs, time, errors, exact numeric/config contracts and benchmark harness across platforms. Commit numeric performance objectives on reference hardware before optimized paths.
2. Build assets/instruments/calendars plus multi-currency ledger, exact accounting, reservations and dormant FX/option readiness.
3. Build event envelopes, source watermarks/heartbeats, sequencer, single-writer session, clocks, timers and queues; replay one file to byte-identical canonical state.
4. Build tick-first market data, books, bars, sparse timelines, historical Parquet/DuckDB loading, quality and atomic dataset publication; prove gaps/holidays/no look-ahead.
5. Build targets/intents, basic portfolio construction/capital allocation/netting, orders/fills/OMS, positions, ledger postings, fees/margin/scenario hooks/risk/liquidation; reach spot/perpetual parity.
6. Build advanced and SimpleStrategy runtimes, scopes/routes, parameters, timers, logs/annotations, state snapshots and representative strategies.
7. Complete the canonical simulated venue/backtest slice and a thin venue path: captured payloads, public market data, private read-only account data, paper and no-transmit shadow. Establish recovery/calibration evidence and the first operational runbooks.
8. Port Python/Rust indicators with catalog/numerical vectors; expand feature graphs, microstructure/latency/cost realism and initial execution algorithms/TCA only after their reference tests.
9. Deliver research workers, benchmarks, optimization, Monte Carlo, significance, candle pipelines, ML and model-governance foundations, experiments and local/distributed scheduling contracts.
10. Deliver `apid`, REST/WS auth, repositories, sessions, downloads, dashboard/frontend workflows, scenario-risk/model views and guarded test administration.
11. Complete one CEX live-adapter certification end to end, including strict capital-limited human-approved canary, sustained reconciliation, backup/failover drills and soak; use the second venue to validate abstractions before broad ports.
12. Extend paper/shadow/A-B drift and real-execution calibration across supported paths. Promote simulation fidelity, execution algorithms, routing and models only through reviewed realism evidence.
13. Pilot FX calendars/accounting/rollover/scenario risk/QuickFIX with one broker/provider.
14. Pilot option chains/lifecycle/Greeks/QuantLib/multi-leg construction/execution and stress risk with one venue.
15. Pilot one EVM chain/protocol with RPC, nonce, gas, signer isolation, transaction/reorg, AMM models and chain scenarios.

## Cross-cutting tracks

- `portfolio_construction` basic allocation/netting is in phase 5; optimizer plugins and advanced mandate/tax policies mature after actual holdings/risk are correct.
- Execution algorithms and TCA begin after canonical OMS/EMS parity; advanced adaptive routing uses calibrated real-execution evidence.
- Ex-ante scenario risk begins with actual/factor/stress primitives in phase 5/9 and expands by asset pilot.
- Alternative-data bitemporal schemas are designed with datasets in phase 4; provider breadth follows research demand.
- Continuous ingest/compaction and object storage join phase 4/9 according to scale evidence; distributed locality remains an extension of the worker protocol.
- Frontend and operator workflows join phase 7/10, using the same authenticated commands as CLI/API.
- Active-standby fencing, RTO/RPO and restore drills are required before broader live availability; colocated-HFT options remain separately measured.

## Control

Each phase has traceable requirements, ADRs, canonical schemas, threat/failure analysis, implementation tasks, tests, benchmarks, calibration where relevant, docs, migration/rollback and owner review. Side-by-side Python/Rust comparison remains until the corresponding capability is promoted. User data migration is rehearsed on copies and produces reconciliation reports.

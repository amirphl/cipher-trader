# Library implementation plans

Each planned library becomes an independent Cargo package with a deliberate `src/lib.rs` public surface, private implementation modules, colocated Rust tests, explicit dependencies, and no application singleton. The eight foundation libraries are implemented; remaining packages follow `delivery/first-vertical-slice.md` and the canonical artifact catalog.

| Library | Principal submodules |
| --- | --- |
| `core` | identity, value primitives, errors, configuration/flags, memory/layout policy |
| `time` | timestamp domains, clocks, synchronization, timezone conversion |
| `numeric` | exact scaled arithmetic support, numerical modes, DSP and linear algebra wrappers |
| `simd` | scalar/vector kernel abstraction and runtime CPU dispatch |
| `rng` | addressable deterministic random streams and frozen distributions |
| `reference_data` | effective-dated metadata, symbology, schedules, rates, corporate actions |
| `instruments` | domain contracts and capabilities built on permanent reference IDs |
| `marketdata` | tick-first facts, normalization, subscriptions and market state views |
| `orderbook` | L1/L2/L3 representation, reconstruction, gap recovery, depth metrics |
| `aggregation` | generic time/tick/volume/dollar/imbalance/volatility aggregation |
| `data_quality` | live and historical validation, findings and quality gates |
| `alternative_data` | bitemporal fundamentals, estimates, macro/news/sentiment, borrow and on-chain observations |
| `event` | typed envelopes, watermark/source metadata and schema registry |
| `engine` | canonical/accelerated execution, boundary sequencing, session loop, timers, queues |
| `replay` | exact full-session replay and forensic record/replay debugging |
| `strategy` | advanced API, SimpleStrategy facade, context, scopes/routes, parameters, annotations |
| `feature` | shared transformation/feature DAG, incremental execution and cache identity |
| `portfolio_construction` | target portfolios, rebalancing, optimizers, capital allocation, netting, self-trade prevention and virtual fills |
| `execution` | intents, execution algorithms, routing, gateway capabilities and reconciliation |
| `order_management` | OMS state machines, identities, deduplication and idempotency |
| `portfolio` | actual positions/lots, aggregation, factor exposures and valuation views |
| `valuation` | centralized as-of pricing policy and curve interfaces |
| `accounting` | double-entry ledger, fees/funding/interest, margin/collateral, settlement/FX |
| `risk` | hierarchical actual/pre-trade controls, scenario/ex-ante risk and independent kill switch |
| `simulation` | orchestration of venue, margin, lifecycle and DEX models |
| `microstructure` | fidelity-aware fill, queue, impact and capacity models |
| `latency` | zero, constant, empirical and timestamp-replay latency models |
| `transaction_cost` | itemized actual/modeled costs, execution-quality TCA and routing feedback |
| `indicators` | candle sources, technical indicator catalog, batch/streaming kernels, parity |
| `analytics` | performance metrics, completed trades, reports, charts/exports |
| `statistics` | confidence, multiple-testing and leakage-safe validation methods |
| `research` | research use cases and canonical/accelerated backtest orchestration |
| `experiment` | run metadata, artifacts and reproducibility manifests |
| `model_governance` | signed registry, approval, champion/challenger, drift, promotion, rollback and retirement |
| `optimization` | studies, search spaces, trials and objective semantics |
| `monte_carlo` | deterministic scenarios, samples and streaming aggregation |
| `storage` | PostgreSQL, Parquet/object stores, atomic ingest/compaction and persistence implementations |
| `dataset` | immutable catalog, versions, revisions, lineage, derived data and query |
| `journal` | append-only durable streams, raw recorder and schema evolution |
| `protocols` | HTTP/WS/FIX/SBE/Protobuf/MessagePack/EVM protocol codecs |
| `transport` | I/O, message transports, TLS, reconnect and typed backpressure |
| `scheduler` | resource quotas, layered/distributed parallelism, data locality, affinity and NUMA |
| `worker` | versioned research task protocol and worker lifecycle |
| `interop` | Python research SDK and Arrow zero-copy boundary |
| `observability` | structured logging, Prometheus metrics, OpenTelemetry traces, audit events |
| `auth` | secret references/providers, credentials, API identity/authorization, signer ports |
| `security` | redacting secret values and artifact/plugin/model trust primitives |
| `api` | versioned DTOs, commands/queries, job/session/risk/model resources, WS topics, legacy adapter |
| `plugin` | versioned C ABI, Rust SDK wrapper, manifests, discovery, capabilities, lifecycle |

The public dependency matrix is maintained in `architecture/boundaries.md`. Where parent and child plans differ, the stricter invariant applies until an ADR explicitly changes it. `architecture/implementation-gap-matrix.md` maps the added professional-platform libraries to tests and delivery gates.

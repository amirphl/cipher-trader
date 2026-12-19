# System architecture plan

## Mission

Build a Rust edition 2024 modular monolith centered on formally specified trading semantics, implemented by a deterministic canonical event engine and a semantically equivalent accelerated research engine. Ports/adapters and optional process separation surround the kernel. The platform preserves Jesse's useful strategy ergonomics and observable behavior while becoming tick-first, multi-asset, multi-currency, reproducible, recoverable, empirically calibrated and safe to extend.

Implementation begins canonical-first with the exact vertical slice in `delivery/first-vertical-slice.md` and an early real-feed/paper/shadow venue path. `architecture/implementation-gap-matrix.md` tracks all professional-platform additions and their evidence.

## Runtime topology

The trading data plane owns market/book state, incremental features, strategy callbacks, target generation, capital allocation/netting, execution algorithms, OMS/EMS, portfolio, valuation, ledger, actual/scenario risk, timers and asynchronous durability coordination. `traderd` composes these pieces for live, paper and shadow sessions; optional `recorderd` captures source/normalized streams. The control plane in `apid` manages authentication, configuration, jobs, reports and dashboard contracts without owning live trading state. `apps/dashboard` provides research and operator workflows over the same public commands. `researchd` schedules isolated `workerd` processes over immutable datasets with locality-aware scheduling. The `jesse` CLI controls these services but contains no business rules.

## Domain decomposition

| Domain | Authority |
| --- | --- |
| Identity, errors, configuration/flags, memory policy | `libs/core` |
| Timestamp domains, clocks and synchronization | `libs/time` |
| Exact/analytical numeric policy, SIMD and random streams | `libs/numeric`, `libs/simd`, `libs/rng` |
| Effective-dated reference facts and symbology | `libs/reference_data` |
| Instrument domain contracts/capabilities and asset rollout | `libs/instruments`, `architecture/asset-class-rollout.md` |
| Tick-first facts, books, aggregations and quality | `libs/marketdata`, `libs/orderbook`, `libs/aggregation`, `libs/data_quality` |
| Bitemporal fundamentals/macro/news/sentiment/borrow/on-chain observations | `libs/alternative_data` |
| Event schemas, canonical/accelerated engines and replay | `libs/event`, `libs/engine`, `libs/journal`, `libs/replay` |
| User callbacks, contexts, routes/scopes, parameters | `libs/strategy` |
| Target portfolios, capital allocation, rebalancing and netting | `libs/portfolio_construction` |
| Intents, execution algorithms, routing/reconciliation and OMS truth | `libs/execution`, `libs/order_management` |
| Positions, lots, factor exposures and valuation | `libs/portfolio`, `libs/valuation` |
| Ledger, fees, funding, interest, collateral, settlement | `libs/accounting` |
| Limits, actual/scenario risk, stale-state policy and kill switches | `libs/risk` |
| Fill/queue/impact, latency, costs/TCA, margin, liquidation and DEX models | `libs/microstructure`, `libs/latency`, `libs/transaction_cost`, `libs/simulation` |
| Shared feature graph and technical indicators | `libs/feature`, `libs/indicators` |
| Metrics, closed trades, charts, exports | `libs/analytics` |
| Statistical validation, research orchestration and model governance | `libs/statistics`, `libs/research`, `libs/optimization`, `libs/monte_carlo`, `libs/model_governance` |
| Immutable datasets, experiments, ingest/compaction and storage | `libs/dataset`, `libs/experiment`, `libs/storage` |
| Protocol codecs, I/O and local/distributed worker/resource scheduling | `libs/protocols`, `libs/transport`, `libs/worker`, `libs/scheduler` |
| Python and Arrow research boundaries | `libs/interop` |
| Logs, metrics, tracing, audit records | `libs/observability` |
| Secure values/trust plus credentials, identity and authorization | `libs/security`, `libs/auth` |
| REST/WS DTOs and control commands | `libs/api` |
| ABI, manifests, discovery, lifecycle | `libs/plugin` |

## Modes

Reference backtest uses the canonical engine, simulated clock, immutable historical source and simulated venue. Accelerated backtest uses the second implementation only where eligibility and parity are proven. Paper uses a real clock/live market data and simulated venue. Shadow adds real account state, emits hypothetical facts and has no transmit port; multiple shadows can A/B against production. Live uses real clocks/feeds and venue adapters. Mode selection is composition-time configuration, not branches that change domain semantics. Strict and low-latency durability are separate typed profiles.

## State and process model

Each session owns all mutable trading state and has exactly one authoritative writer. Immutable normalized events enter through bounded queues and watermark-driven boundaries. I/O workers, parser workers, pure staged computations and persistence workers cannot mutate authoritative session state. Research parallelism uses independent processes by default. Measured scale-out follows `architecture/scaling-and-partitioning.md`; failover follows externally fenced single-active ownership.

## Extensibility rules

New asset classes add instrument specifications, lifecycle events, valuation, accounting, actual/scenario risk and simulation policies without venue-name branches. New venues implement ports and advertise capabilities. New execution mechanisms and algorithms add typed intents/state machines rather than overloading order semantics. New data providers preserve availability/revision lineage. Optional integrations remain outside the kernel and activate at composition roots.

## Delivery gates

The first vertical slice ends at a reconciled ledger, deterministic report, recoverable journal/snapshot and repeatable benchmark for one tiny legacy strategy, plus real-feed/paper/shadow evidence for one venue path. No broad adapter or indicator port begins before event, numeric, instrument, ledger, allocation/OMS and parity foundations are proven. Each later phase preserves prior golden outputs or records an intentional compatibility break. Production requires the full evidence ledger, including calibration, failover/restore and operator runbooks appropriate to enabled features.

# Target package manifest and phase ownership

Phase numbers follow `delivery/migration.md`. Ordered implementation units and grouped delivery gates follow `delivery/implementation-order.md`. Two phases such as 7/11 mean an early canonical/external slice followed by full certification.

## Applications and sidecars

| Package | First phase | Direct role |
| --- | ---: | --- |
| `apps/cipher` | 1 | CLI, diagnostics and local orchestration |
| `apps/traderd` | 7/11 | Real-time canonical session composition, early paper/shadow, certified live supervision |
| `apps/researchd` | 9 | Research job and local/distributed worker coordination |
| `apps/apid` | 7/10 | Early session health/control contracts; full REST/WS control plane and frontend host |
| `apps/workerd` | 9 | Isolated research/feature/scenario task execution |
| `apps/recorderd` | 7/11 | Raw/normalized recording for replay and real-execution calibration |
| `apps/dashboard` | 7/10 | Early operator health/reconciliation views; full research/risk/deployment/replay frontend |
| `sidecars/optunad` | 9 | Temporary Optuna study service |
| `sidecars/ml-trainer` | 9 | Temporary arbitrary sklearn training |
| `sidecars/mcpd` | 10 | Temporary official-SDK MCP service |

## Libraries

| Package | First phase | Required lower-level packages |
| --- | ---: | --- |
| `libs/core` | 1 | Rust edition 2024 only; foundational values/config/memory policy |
| `libs/time` | 1 | core; `chrono`/`chrono-tz` implementation hidden |
| `libs/numeric` | 1 | core; selective nalgebra/ndarray/statrs |
| `libs/simd` | 1/8 | optional reviewed portable SIMD crate or scoped architecture intrinsics |
| `libs/rng` | 1 | core; evaluated counter-based generator |
| `libs/reference_data` | 2 | core, time, numeric exact types |
| `libs/instruments` | 2 | core, time, reference_data views |
| `libs/event` | 1 (IP-02) | core, time; base envelopes, watermark/heartbeat metadata and schema registry; no codec dependency |
| `libs/accounting` | 2 | core, instruments, numeric exact operations |
| `libs/engine` | 3 | core, time, event plus injected domain ports |
| `libs/marketdata` | 4 | core, time, instruments, event, reference_data |
| `libs/orderbook` | 4 | core, marketdata facts |
| `libs/data_quality` | 4 | core, time, immutable event/dataset views |
| `libs/aggregation` | 4 | event, time, marketdata views |
| `libs/alternative_data` | 4/9 | core, time, event/reference identities and dataset ports |
| `libs/execution` | 5/7 | core, instruments, accounting/portfolio/allocation ports; algorithms after OMS reference |
| `libs/order_management` | 5 | event, execution order facts, snapshot ports |
| `libs/portfolio` | 5 | core, instruments, marketdata, accounting views |
| `libs/portfolio_construction` | 5 | instruments, portfolio/accounting/valuation views, exact reservations and risk ports |
| `libs/valuation` | 5 | instruments, marketdata, reference_data, numeric |
| `libs/risk` | 5/9 | execution/allocation intents, portfolio/accounting/health snapshots; numeric/rng scenario models |
| `libs/microstructure` | 5/8 | marketdata/orderbook views, rng, event and calibration artifacts |
| `libs/latency` | 5/8 | time, rng, event scheduling ports and empirical artifacts |
| `libs/transaction_cost` | 5/8 | reference_data, accounting exact types; execution/market views for TCA |
| `libs/simulation` | 5/7 | engine-facing ports and domain model libraries |
| `libs/plugin` | 6 | core plus C ABI/SDK contracts |
| `libs/strategy` | 6 | SDK surface over market/execution/portfolio-construction/risk views |
| `libs/feature` | 7/8 | event/market/alternative-data views, numeric, dataset cache ports |
| `libs/analytics` | 7 | numeric and immutable domain observations |
| `libs/statistics` | 7/9 | numeric, rng and immutable research records |
| `libs/indicators` | 8 | numeric, simd, feature, marketdata views |
| `libs/dataset` | 4/7 | core, event/reference/revision schemas and storage ports |
| `libs/experiment` | 7 | core, dataset/model/calibration identities; artifact repository ports |
| `libs/optimization` | 9 | experiment, rng, worker command records |
| `libs/monte_carlo` | 9 | experiment, rng, statistics, worker records |
| `libs/model_governance` | 9 | core, security, experiment/research artifact and dataset identities |
| `libs/scheduler` | 9 | core, observability/worker/artifact ports; topology and locality metadata |
| `libs/worker` | 9 | core, dataset/experiment identities, protocol-neutral messages |
| `libs/research` | 7/9 | engine, strategy, simulation, analytics, dataset/worker ports |
| `libs/journal` | 4/7 | core, event/watermark schemas; storage byte ports |
| `libs/replay` | 7/11 | journal, engine, strategy/algorithm/allocation snapshots and plugin ports |
| `libs/storage` | 4/7 | repository implementations; sqlx, Arrow/Parquet, DuckDB Rust bindings and reviewed object-store ports |
| `libs/protocols` | 7/10/11 | core; optional protocol-specific private dependencies |
| `libs/transport` | 7/10/11 | core; Tokio/reqwest/tokio-tungstenite/rustls and message transports |
| `libs/interop` | 9 | dataset/research public records; PyO3/Arrow privately |
| `libs/observability` | 1 | project structured logger, Prometheus, optional OpenTelemetry/Tracy |
| `libs/security` | 1/6 | core; approved signature/secure-value primitives for plugins/models/artifacts |
| `libs/auth` | 7/10/11 | core, security; approved secret providers and control identities |
| `libs/api` | 7/10 | core and transport-neutral resource records |

## Adapters

The top-level `adapters/` area contains integrations outside reusable domain libraries. Protocol mechanics live in `libs/protocols`; venue/provider policy remains in adapters.

| Package | First phase | Promotion rule |
| --- | ---: | --- |
| historical exchange importers | 4 | shared provider contract plus per-product fixtures |
| Massive provider | 4 | stocks/currencies/indices/futures contract suite |
| alternative-data providers | 4/9 | bitemporal publication/availability/revision and entity-mapping certification |
| custom files | 4 | bounded preview/stage/verify/register workflow |
| first CEX external slice | 7 | captured/public/private-read-only/paper/shadow and reconciliation gates |
| first CEX live certification | 11 | testnet/demo, human-approved limited canary, backup/failover and soak certification |
| remaining CEX adapters | after 11 | one-by-one certification; no inherited live status |
| notifications | 7/10/11 | asynchronous, redacted, nonblocking delivery |
| FX/QuickFIX broker | 13 | demo/paper/shadow and calendar/accounting/scenario proof |
| DEX EVM/protocol | 15 | signer isolation, fork/testnet/reorg/scenario proof |

## Cross-cutting packages

Tests and fixtures start in phase 0. Accepted ADRs, canonical schemas, Cargo, dependency lock, formatting, static analysis, CI, documentation, licenses/SBOM and benchmark harness start in phase 1. Benchmarks and real-execution calibration precede optimization promotion. High availability/DR evidence gates broader live availability. `architecture/implementation-gap-matrix.md` and `architecture/production-readiness.md` remain synchronized with this manifest.

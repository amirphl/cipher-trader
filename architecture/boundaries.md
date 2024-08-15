# Module boundaries and dependency plan

## Objective

Make architecture enforceable through separate Cargo targets and narrow public Rust module surfaces. Folder layout alone is insufficient. Cycles are build failures, and infrastructure types may not leak into domain APIs.

## Dependency layers

1. `core`, `time`, `numeric`, `simd`, `rng` and secure value primitives are foundational and independent of venues, databases, HTTP and UI.
2. `reference_data`, `instruments` and `event` own stable identities/facts; market data, order books, quality, aggregation and bitemporal `alternative_data` build on their immutable contracts.
3. `accounting`, `order_management`, `portfolio` and `valuation` own Tier 0/1 actual state. `portfolio_construction` consumes their read-only views and produces targets/allocation/netting/reservation demands; `execution` and actual/scenario `risk` consume ports but not concrete adapters.
4. `engine` orchestrates domains, watermark boundaries and staged dispatch; journal/replay bind through ports. None depends on PostgreSQL, Redis, API frameworks, FIX sessions or blockchain clients.
5. `strategy`, `feature`, `indicators`, microstructure/latency/cost/TCA, execution algorithms and simulation consume stable domain surfaces. Execution algorithms emit child intents through allocation/risk/OMS and never own venue truth.
6. Statistics/research/experiment/optimization/Monte Carlo/model governance add no live-path dependency. Model governance supplies only signed immutable activation records and health observations to live composition.
7. `dataset` owns artifact meaning while `storage` implements persistence, atomic ingest/compaction and object-store layouts. `protocols` owns codecs while `transport` owns delivery; venue/data adapters compose both.
8. `worker`, `scheduler`, `interop`, `observability`, `auth`, `api` and adapters are outward-facing or orchestration layers and may not become required by the trading kernel. Distributed locality cannot change deterministic semantics.
9. Applications and `apps/dashboard` are composition/presentation roots and may depend on public libraries/API contracts; libraries never depend on applications or frontend types.

## Forbidden leakage

- PostgreSQL rows, DuckDB handles, Arrow tables, JSON DOM objects, HTTP request objects, Redis clients, FIX/SBE messages and RPC payloads do not cross into core domain contracts. Arrow is permitted only at explicit dataset/interop boundaries.
- Third-party clock, decimal, UUID, error, logging, optimizer, object-store, frontend and model-runtime types are wrapped at boundaries.
- No library imports a singleton application context.
- No adapter directly updates orders, balances, positions, targets, allocations or risk; it emits normalized facts for the session writer.
- No strategy receives mutable references to engine stores or bypasses portfolio allocation/netting and final account risk.
- No execution algorithm directly mutates OMS truth, retries ambiguous submissions blindly or loads unapproved self-updating routing/model artifacts.
- No persistence repository returns an ORM-like active record. Physical compaction cannot change immutable dataset meaning.

## Port design

Ports are small behavior-oriented contracts for clocks, event/watermark sinks/sources, execution venues/algorithms, market/alternative-data providers, target allocators/optimizers, scenario models, model registries/inference, repositories, journals, snapshots, signers, secrets, object stores, metrics and notifications. They return typed values/errors, define cancellation/timeout and state whether calls are synchronous, asynchronous, durable, deterministic or idempotent.

## Data-transfer boundaries

Adapters validate external data before constructing immutable normalized messages. Alternative data also preserves publication, availability and revision times. The API/frontend maps versioned DTOs to commands/queries without direct domain mutation. Storage maps domain snapshots/records to schemas and physical compaction preserves content identity. Conversion is explicit and tested in both directions.

## Enforcement plan

- Maintain a declared target dependency matrix and compare it with generated build graphs in CI.
- Give each library a deliberate `src/lib.rs` public surface, private implementation modules, colocated tests, and one package owner.
- Ban broad `utils`, `helpers`, `common` and `misc` modules; reusable operations belong to named domains.
- Run Cargo dependency and public-API audits after the initial port stabilizes.
- Review every third-party package against `third-party.md`, license/security policy and hot-path/determinism impact.

## Completion criteria

All public types have a single owner, every dependency edge is documented, no cycle exists, adapter/algorithm/model/storage tests can replace infrastructure with fakes, and the canonical engine links and runs without control-plane, frontend, database, Redis, Python, FIX, object-store, remote-cluster or DEX packages.

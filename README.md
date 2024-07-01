# Cipher Trader C++23 rewrite planning set

This directory is a documentation-only blueprint for rewriting Jesse as an extensible C++23 multi-asset trading and research platform. No C++, build scripts, schemas, generated sources, or runtime configuration are part of this step.

`plan.md` is the base architectural authority. `extra.md` is the quantitative-platform requirements addendum and refines the base plan wherever it is more specific. `third-party.md` is the dependency authority. The `jesse/` source tree is the behavioral oracle and migration inventory; it is not the target design.

## Reading order

1. `architecture/system.md` defines the system shape and invariants.
2. `architecture/boundaries.md` defines dependency direction and ownership.
3. `architecture/events-and-determinism.md` defines common runtime semantics.
4. `architecture/baseline.md` identifies the exact planning and Jesse inputs.
5. `architecture/source-coverage.md` maps every legacy package to a target owner.
6. `libs/README.md` indexes the domain libraries.
7. `apps/README.md`, `adapters/README.md`, and `sidecars/README.md` cover deployables and external integration.
8. `tests/README.md` and `delivery/README.md` define proof and sequencing.
9. `architecture/extra-feature-matrix.md` traces every numbered requirement in `extra.md` to an owning plan and verification surface.
10. `architecture/implementation-gap-matrix.md` traces the full professional-platform review to owners, priorities and proof.
11. `architecture/implementation-readiness.md`, `architecture/schema-artifact-catalog.md`, `docs/adr/`, and `delivery/first-vertical-slice.md` define the next implementation step.

## Planned top-level packages

| Area | Purpose |
| --- | --- |
| `apps` | Thin executable composition roots: CLI, live engine, research coordinator, control API and research/operator frontend. |
| `libs` | Reusable domain and infrastructure libraries with enforced one-way dependencies. |
| `adapters` | Venue, provider, protocol, and notification integrations. |
| `sidecars` | Temporary process-isolated Python compatibility services for MCP, Optuna, and sklearn training. |
| `tests` | Unit, integration, parity, fuzz, recovery, and end-to-end verification plans. |
| `delivery` | Build, CI, packaging, migration, release, and governance plans. |

## Non-negotiable decisions

- One formal trading-semantics specification governs two implementations: a canonical event engine for live, paper, shadow, debugging, and reference replay, and an accelerated research engine. Differential parity is a release invariant.
- Market data is tick/quote/order-book first; every bar family is a versioned derived dataset.
- Each trading session has one authoritative state-writing event loop; concurrency occurs at I/O boundaries, through deterministic immutable staged computation, and across sessions. Internal partitioning requires measured justification and an ADR.
- Instrument, venue, and execution mechanism are independent concepts.
- Money, price, quantity, fees, balances, and token amounts use exact scaled representations; floating point remains appropriate for analytics.
- Runtime domain objects are not persistence records.
- No global mutable store, router, or configuration exists.
- Execution events cannot be silently lost; live recovery combines journal replay, snapshots, and venue reconciliation.
- Public third-party plugins use a versioned C ABI with a C++ wrapper, never an exposed C++ ABI.
- DEX execution is transaction-oriented and is not disguised as a central-limit-order-book order.
- Behavioral parity is accepted only through frozen fixtures and explicit compatibility decisions.
- Simulation realism additionally requires out-of-sample calibration against captured real executions and disclosed sensitivity ranges.
- Strategy targets/intents pass through central capital allocation, cross-strategy netting and shared reservations before final account risk and OMS/EMS execution.
- Strict journaling synchronously reaches its required durability boundary before transmission; low-latency asynchronous journaling is a separate typed profile with an explicit recovery gap.
- Live equal-time visibility uses journaled source watermarks/heartbeats and explicit degraded-boundary policy.
- Portfolio construction, execution algorithms/TCA, ex-ante scenario risk, model governance, point-in-time alternative data, high-rate data operations, operator frontend, HA/DR and distributed/low-latency profiles have named owners in the implementation-gap matrix.

## Planning-document contract

Every module plan states its scope, boundaries, owned concepts, dependencies, interactions, migration coverage, implementation sequence, verification, and completion criteria. Child plans refine their parent and may not weaken a parent invariant. Any future contradiction is resolved in this order: accepted ADR, `extra.md` where it deliberately refines the base plan, `plan.md`, `third-party.md`, normative specifications and architecture plans, module plans. `architecture/implementation-gap-matrix.md` must remain synchronized with new review findings and professional-platform additions.

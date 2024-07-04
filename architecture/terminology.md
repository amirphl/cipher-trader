# Canonical terminology plan

## Core distinctions

| Term | Meaning |
| --- | --- |
| Asset | A currency, token, equity, index reference, commodity, or other economic unit. |
| Instrument | A tradable contract with identifiers, precision, lifecycle, and settlement rules. |
| Venue | The organization/protocol where an execution occurs. |
| Execution mechanism | CLOB, RFQ, FIX broker flow, AMM swap, or on-chain transaction semantics. |
| Account | A venue-facing custody/margin boundary. |
| Portfolio | Aggregated positions, cash, collateral, exposures, and valuation across scopes. |
| Ledger | Authoritative balanced accounting entries and balances. |
| Position | Economic exposure derived from fills/lifecycle events, not an exchange object. |
| Order intent | Desired CLOB/RFQ action before venue acknowledgment. |
| Swap intent | Desired on-chain exchange with route/slippage/deadline constraints. |
| Event | Immutable fact accepted into the ordered session timeline. |
| Command | Request to change state; it may be rejected and is not itself a fact. |
| Canonical engine | Boundary-by-boundary reference implementation used for live, paper, shadow and exact replay. |
| Accelerated engine | Research implementation allowed to batch/skip only under formal semantic parity. |
| Session | Isolated state-owning engine instance with a clock and configuration snapshot. |
| Strategy scope | Instruments/accounts/portfolio partitions a strategy may observe and act upon. |
| Route | Compatibility/configuration mapping from subscriptions and scope to a strategy. |
| Bar | Generic interval market-data aggregation; candle is the legacy/API term for OHLCV bars. |
| Dataset version | Immutable content-addressed data partitions plus schema, quality and lineage metadata. |
| Feed health | Evidence-backed state describing freshness, sequencing, gaps and reconstruction readiness. |
| Shadow strategy | Strategy running on live state through a composition that can emit only hypothetical orders/fills. |
| Watermark | Monotonic source promise that all eligible facts through a normalized event time have been delivered, subject to late/correction policy. |
| Availability boundary | Closed ordered set of facts that strategies may observe atomically, with journaled closure evidence. |
| Target portfolio | Desired positions/weights/constraints produced before rebalancing and executable-order creation. |
| Allocation | Versioned assignment of shared capital, margin and risk budgets to strategies/scopes. |
| Netting | Policy-controlled aggregation of compatible strategy demands with exact source attribution and virtual fills. |
| Execution algorithm | Crash-safe stateful scheduler/router that emits child intents without bypassing allocation, risk or OMS. |
| Scenario risk | Forward-looking loss, tail, liquidity and stress estimates distinct from actual venue facts and descriptive metrics. |
| Model governance | Signed versioned approval, deployment, drift monitoring, promotion, rollback and retirement of model artifacts. |
| Availability time | Earliest time an external observation was knowable to the system, distinct from its economic effective/publication time. |
| Fencing epoch | Externally validated ownership generation that prevents a prior writer from transmitting after failover. |
| RTO/RPO | Approved recovery-time objective and recovery-point objective for a named failure/deployment profile. |
| Mark | Valuation price selected by a documented policy. |
| Reporting currency | Currency into which portfolio values and metrics are converted. |

## Naming policy

Use `venue` rather than `exchange` in generic domain code. Use `exchange` only in legacy DTOs or when the external organization uses that term. Use explicit `spot`, `perpetual`, `future`, `fx_spot`, and `option` instrument specifications rather than a generic market-type string.

Use `exchange_event_time`, `gateway_receive_time`, `normalized_time` and monotonic `local_receive_time` for feed facts; preserve `effective_time` for accounting/lifecycle activation and explicitly typed processing/timer clocks. Legacy `event_time`/`ingestion_time` fields map through compatibility schemas. All timestamp units, domains, uncertainty and timezone assumptions are types or metadata, never conventions hidden in integers.

## Evolution

New terminology is added here before public APIs adopt it. Aliases used by the legacy API must be documented with removal/version policy. Conflicting uses in module plans defer to this glossary.

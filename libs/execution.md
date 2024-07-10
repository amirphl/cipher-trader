# `execution` library plan

## Responsibility

Own execution intents, normalized order/fill facts, EMS/routing, stateful execution algorithms, capability negotiation, account-stream gateway application and reconciliation. The extracted `order_management` library owns OMS state machines, identity, deduplication and effectively-once transitions; this plan supplies a compatibility facade during migration. `execution/algorithms` owns TWAP/VWAP/participation, shortfall, iceberg, pegged, market-making, multi-leg and smart-routing workflows without bypassing portfolio allocation, risk or OMS.

## Execution abstraction

Execution intent is a tagged family: CLOB order, RFQ request/acceptance, and on-chain swap/transaction. Common correlation exists, but mechanism-specific fields and lifecycle are not flattened. Venue ports advertise capabilities such as market/limit/stop, time-in-force, post/reduce-only, amend, OCO, batch, position mode, margin modes, RFQ, or private relay.

## OMS integration

Order management tracks requested, acknowledged, executed, remaining and canceled quantities; average fill; exact fees; internal/client/venue IDs; timestamps; rejection/cancel reason and venue truth. Execution submits validated intents and feeds normalized facts into that state machine. A canceled order may receive a late fill only through the normative venue-race transition.

## Routing and durability

Pre-trade risk approves intents before routing. Strict durability journals before send; low-latency records its gap. Retry uses stable client IDs when supported and an ambiguity workflow otherwise. Adapters emit facts only; OMS owns state.

## Migration and proof

Cover Jesse Broker/API/Sandbox, Order model/service/store/repository, smart order choice, conflicts, sorting, partial fills, reduce-only, protective orders, and live lookup/history. Model-based tests enumerate transitions; fault tests cover duplicate/out-of-order acks/fills, reconnect, unknown submission, cancel-fill races, capability rejection, and idempotent recovery.

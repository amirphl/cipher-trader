# Availability, durability, and recovery plan

## Failure domains

The dashboard/API, research coordinator/workers, database/reporting store, recorder, market-data connection, account/order stream, execution channel, strategy worker, notification system and individual session are separate failure domains. A control-plane/reporting/cache crash must not terminate trading when the data plane and required local journal are healthy.

## Health states

Every session maintains independent health for market data, account data, execution connectivity, clock synchronization, journal durability, snapshot age, reconciliation, and risk. Overall readiness is derived from policy rather than a single boolean. Stale account/order state fails closed for new exposure. Stale market data invokes a configured action: reject new orders, cancel quotes, flatten, or manage existing exposure only.

## Durability modes

Strict mode persists an order intent durably before transmission and is the default. Low-latency mode transmits first and journals asynchronously, records the durability gap, and requires venue reconciliation after restart. Both modes use stable client order IDs and idempotent retry semantics.

## Recovery workflow

Recovery validates independently versioned configuration, SDK/plugin and journal schemas, loads the newest compatible engine/strategy snapshots, replays market/account/order/timer/strategy journal records after their sequence, restores timers and local state, connects to the venue, fetches open orders/positions/balances/fills/funding/executions from a safe cursor, computes discrepancies, applies an approved deterministic policy and only then leaves recovery mode.

Discrepancies are classified `Expected`, `Recoverable`, `Unsafe` or `Unknown`, including unknown/missing venue orders, missing/duplicate fills, quantity/status, balance/position/funding, stale-cancel and ambiguous-submission differences. Only explicitly safe reports auto-resume. Unknown outcomes are never guessed; the system can remain blocked while observing/canceling, and an independent kill switch remains available.

## High availability scope

Initial releases favor reliable single-active session ownership over active-active trading. Optional standby processes may monitor journals and take over only with externally enforced fencing epochs and venue-safe idempotency. Split-brain prevention is mandatory before automatic failover. `architecture/high-availability-and-disaster-recovery.md` owns redundant feeds/gateways, backup dependencies, RTO/RPO, restore drills, host/site loss and capital-safe reactivation. Control-plane horizontal scaling is independent and may use ordinary stateless-service techniques.

## Verification

Fault-injection tests terminate processes before and after every order lifecycle durability boundary, cut network streams, corrupt journal tails, delay database writes, return conflicting venue state, and repeat recovery. Acceptance requires no duplicate logical order, no silently lost fill, explicit unresolved discrepancies, and reproducible post-recovery state.

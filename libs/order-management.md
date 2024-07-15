# `order_management` library plan

## Responsibility

Own venue-neutral OMS state machines, external-event deduplication, client/external identity mapping and effectively-once state transitions. `execution` owns intents, routing and gateway ports; order management owns the resulting order truth.

## Model

Transitions conform to the order-lifecycle specification and store external trade, execution, order-event and sequence IDs. Network delivery is assumed at-least-once and reorderable. Dedup state participates in snapshots/recovery; conflicting duplicates produce an unsafe reconciliation finding.

## Migration and proof

Move the existing `execution/oms` implementation plan behind this library while retaining a compatibility facade. Generate tests from transition tables and fuzz duplicate/raced sequences. Completion requires deterministic state after reconnect and no double accounting for a repeated venue fact.

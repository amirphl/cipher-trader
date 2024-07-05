# Event-ordering semantics

Status: normative implementation contract, version 1. Changes require an ADR, specification version change, and canonical/accelerated conformance fixtures.

## Terms and inputs

A **source fact** is an immutable external observation. A **command** requests an action and may fail. An **effect** records a state change caused by an accepted command or source fact. An **observation** is derived output for strategies, APIs, or reports. These categories use different envelopes and cannot be substituted for one another.

Each source has a stable `SourceId`. Each accepted fact has a session-unique `IngestionSequence`, assigned once by the session ingress. Source sequences are interpreted only under the source's versioned sequence policy, including reset, wrap, independent-channel, and absent-sequence behavior. Duplicate external identities are deduplicated before dispatch; the same identity with conflicting content is an unsafe quality event.

## Availability boundaries and watermarks

A market-data availability boundary is identified by normalized event time `T`. It contains all eligible market facts at `T` from every required source in the session subscription set.

Every source publishes a monotonic **watermark** `W`. A watermark at `W` asserts that the source has delivered every eligible fact with normalized event time less than or equal to `W`, subject to its documented late/correction policy. A heartbeat can advance a watermark without manufacturing a market event. End-of-input sets the historical watermark to infinity. Watermark advances, closure reasons, and source-health changes are journaled so replay uses the same boundaries.

A boundary `T` closes when every healthy required source has `W > T`. This strict inequality includes all facts at `T`. A source with no events must still advance watermarks through ordered historical input or live heartbeat policy. Sources with independent channels declare how their watermarks combine.

Live sources may close a degraded boundary after a configured source-timeout policy only if that source is simultaneously marked degraded and the associated risk policy runs. The journal records `TimedOut` closure. A late fact never gets silently inserted into an already-closed boundary. If late facts are forbidden for that subscription, the session remains exposure-paused until recovery or reconciliation.

Execution and account facts use lossless, sequence-validated ingress lanes and are not held behind an unrelated market-data watermark. Their inclusion at equal normalized time is deterministic: all eligible execution/account facts in the closed dispatch boundary are applied before derived execution, lifecycle, timer, and strategy stages.

## Canonical ordering

Within a closed boundary, apply source facts in this order:

1. Session and instrument-control facts.
2. Account, balance, execution, order, funding, and settlement facts.
3. Market facts by normalized event time, `SourceId`, validated source sequence, then `IngestionSequence`.
4. Chain facts by chain, block/transaction/log ordering policy, then `IngestionSequence`.

`SourceId` is a registered stable integer, not process registration order. Missing source sequences use the source policy's normalized sequence surrogate. Replay sorts only facts that were actually available at that boundary; it cannot use future file contents to improve live ordering.

After source facts, dispatch stages are:

1. Validate and apply account/execution/market/chain state.
2. Reconstruct books and derive completed bars and incremental features.
3. Evaluate matching, protective orders, funding, margin, liquidation, expiry, exercise, assignment, and settlement in their owning specification order.
4. Apply automatic risk reactions.
5. Dispatch due market-session and timer callbacks, ordered by timer due time, registration sequence, and timer handle.
6. Invoke eligible strategy callbacks in stable strategy registration order.
7. Validate resulting intents through portfolio allocation/netting and pre-trade risk, then apply OMS transitions.
8. Reach the configured durability boundary and emit venue commands.
9. Publish immutable observations and the boundary state fingerprint.

Derived facts enter a named later stage or the next boundary. They never reenter the currently iterating container. One strategy cannot observe another strategy's uncommitted intent from the same callback stage.

## Late facts, corrections, and gaps

- A duplicate with identical canonical content is acknowledged without another state transition.
- A fact arriving before its boundary closes joins that boundary.
- A late fact after closure follows the source's versioned correction policy. Live processing emits a correction at a new availability boundary with a link to the original fact and boundary; it does not erase callbacks or rewrite history. Accounting corrections use reversals or superseding postings.
- A late fact that changes execution or account truth triggers reconciliation and may block new exposure.
- Invalid, ambiguous, or unsupported facts are quarantined with evidence. They are not normalized into defaults.
- A book sequence gap prevents tradable book publication until snapshot/delta recovery completes.

Historical reruns over a corrected immutable dataset are new runs with new dataset and result identities. They do not claim to reproduce the prior live run unless the recorded correction timeline is also replayed.

## Timer and callback rules

A timer becomes eligible only when the simulated or real processing clock reaches its due time and its boundary is dispatched. Canceling a timer before its dispatch stage prevents the callback; cancellation after eligibility is recorded but cannot retract an executed callback. Recurring timers schedule from the prior due time or completion time only under their declared policy, with explicit catch-up and coalescing limits.

Strategy callbacks for a boundary observe one immutable snapshot. Context views expire at callback return. Exceptions and budget overruns follow strategy runtime policy without discarding execution/account facts.

## Acceleration and proof obligations

An accelerated engine must produce identical source-fact application, callback sequence, intents, OMS transitions, exact ledger postings, timers, and boundary fingerprints. It may skip a span only after proving that no source event, watermark transition, timer, lifecycle event, stateful feature, callback eligibility, or required observation exists in that span.

Conformance fixtures cover idle sources, heartbeats, skewed sources, timeout closure, equal-time fills and market events, late corrections, reconnect duplicates, timer cancellation races, multi-instrument visibility, chain reorgs, and route/registration-order permutations. The drift report identifies the first differing boundary and dispatch stage.

# Order-lifecycle semantics

Status: normative implementation contract, version 1. Venue adapters normalize into this model and cannot invent additional core states.

## Identity and quantities

A logical order owns a stable `OrderId` for its entire amend/replace history. Each revision has an `OrderRevision`, optional `ClientOrderId`, and zero or more venue order IDs. An execution has a stable internal `FillId` and a namespaced venue execution/trade identity when supplied.

Requested, venue-acknowledged, cumulative-filled, remaining, canceled, and effective quantities are distinct exact values. Average execution price is derived from exact price-times-quantity sums under the instrument's rounding policy. Fees are fill-level immutable components and never overwrite order quantities.

## Core states

- `Created`: request constructed but not admitted.
- `Validated`: local schema, scope, allocation, and pre-trade checks passed.
- `PendingJournal`: strict durability is incomplete.
- `ReadyToSubmit`: transmission is permitted.
- `Submitting`: a send attempt exists and no authoritative response is resolved.
- `SubmissionUnknown`: timeout/disconnect leaves venue acceptance unresolved.
- `Acknowledged`: venue accepts the current revision; it may be working or inactive under venue rules.
- `PartiallyFilled`: cumulative fill is greater than zero and below effective requested quantity.
- `PendingCancel`: cancel requested while the order remains fill-eligible until venue confirmation.
- `PendingReplace`: replace requested; the prior revision remains authoritative until replacement acceptance.
- `Filled`: effective remaining quantity is zero through executions.
- `Canceled`: venue confirms cancellation; cumulative fills remain recorded.
- `Rejected`: venue or local admission rejects the request/revision before acceptance.
- `Expired`: venue or model expires the order under its time-in-force/calendar policy.
- `Suspended`: venue reports a nonterminal halt or suspend state where supported.

`SubmissionUnknown` blocks blind retry and new exposure where policy requires. Reconciliation resolves it through client/venue IDs and order/execution history. A missing venue response is not a rejection.

## Transition table

| Current | Event | Next | Required effects |
| --- | --- | --- | --- |
| Created | Admit | Validated | Record admission decision and input fingerprint. |
| Created/Validated | LocalReject | Rejected | Record typed reason; no venue command. |
| Validated | StrictJournalRequested | PendingJournal | Persist intent identity and revision. |
| PendingJournal | Durable | ReadyToSubmit | Record durability sequence. |
| Validated | LowLatencySubmit | Submitting | Record durability gap before/at send. |
| ReadyToSubmit | Send | Submitting | Record attempt, adapter, and send timestamp. |
| Submitting | Acknowledge | Acknowledged or PartiallyFilled | Map venue ID and acknowledged fields. |
| Submitting | Reject | Rejected | Record normalized/raw reason reference. |
| Submitting | TimeoutOrDisconnect | SubmissionUnknown | Start ambiguity and reconciliation policy. |
| SubmissionUnknown | FoundActive | Acknowledged or PartiallyFilled | Reconcile all missed fills first. |
| SubmissionUnknown | FoundTerminal | Filled/Canceled/Rejected/Expired | Import authoritative history idempotently. |
| SubmissionUnknown | ProvenAbsent | Rejected | Use explicit `NotAccepted` reason, never inferred absence. |
| Acknowledged | PartialFill | PartiallyFilled | Apply one deduplicated execution and accounting emission. |
| PartiallyFilled | PartialFill | PartiallyFilled | Accumulate exact execution fields. |
| Acknowledged/PartiallyFilled | FullFill | Filled | Apply execution, zero remaining, release residual reservations. |
| Acknowledged/PartiallyFilled | CancelRequest | PendingCancel | Retain fill eligibility and cancel-pending evidence. |
| PendingCancel | Fill | PendingCancel or Filled | Apply race fill; state remains cancel-pending if quantity remains. |
| PendingCancel | CancelAck | Canceled or Filled | Use cumulative fills to select final state. |
| PendingCancel | CancelReject | Acknowledged or PartiallyFilled | Restore working state from cumulative fill quantity. |
| Acknowledged/PartiallyFilled | ReplaceRequest | PendingReplace | Record prior and proposed revisions. |
| PendingReplace | ReplaceAck | Acknowledged or PartiallyFilled | Activate new revision atomically with cumulative fills. |
| PendingReplace | ReplaceReject | Acknowledged or PartiallyFilled | Prior revision remains authoritative. |
| Acknowledged/PartiallyFilled | Expire | Expired or Filled | Use cumulative fills to select final state. |
| Acknowledged/PartiallyFilled | Suspend | Suspended | Record venue status and risk health. |
| Suspended | Resume | Acknowledged or PartiallyFilled | Restore status from venue truth. |
| Canceled | LateFill | Canceled or Filled | Apply only a validated cancel/fill race; emit reconciliation evidence. |

Any transition not listed is invalid. Invalid or conflicting facts trigger a visible error and reconciliation; they never silently reset the order. `Filled`, `Rejected`, and `Expired` cannot regress. A venue execution correction creates a linked correction/reversal fact and reconciliation workflow rather than rewriting the original fill.

## Cancel/fill races and corrections

A fill received after cancellation is valid only if venue semantics establish that it executed before cancellation became effective or the venue explicitly reports such a race. The fill updates cumulative quantity and ledger/position effects exactly once. A canceled order can remain `Canceled` with nonzero cumulative filled quantity. A conflicting duplicate execution ID, amount, price, or order mapping is `Unsafe`.

Amend/replace never resets cumulative fill quantity or logical identity. Reduce-only validation uses current projected position and all earlier sibling intents at the same dispatch stage. Post-only rejection, price-collar rejection, and time-in-force expiry are normal typed outcomes.

## Contingent and multi-leg orders

Parent/child, OCO, bracket, and multi-leg groups have separate group state and per-leg orders. Activation of children follows the parent's authoritative execution boundary. OCO sibling cancellation follows the first eligible fill according to the venue/model race policy; concurrent fills are retained as real exposure and escalated if overfill occurs.

A multi-leg group records desired atomicity but acquires it only when the venue capability proves native atomic execution. Otherwise leg progress, hedge/unwind state, timeout, and residual exposure are explicit. No synthetic group fill hides partial legs.

## Idempotency and recovery

Outbound commands use `(SessionId, OrderId, OrderRevision, CommandKind)` as the logical idempotency key, with adapter-safe client IDs derived deterministically. Inbound dedup uses venue external identity where available and a versioned source provenance key otherwise. Accepted event identity, OMS transition, and accounting-emission identity commit atomically at the session semantics level.

Snapshots retain open orders, recent terminal orders, ambiguity records, revision maps, and the complete dedup horizon. Recovery replays local facts and then reconciles venue truth before exposure-increasing submission. Generated transition tests cover every legal transition, illegal transition, duplicate, reordering, reconnect, late fill, correction, and crash boundary.

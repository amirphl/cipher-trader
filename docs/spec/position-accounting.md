# Position and accounting semantics

Status: normative implementation contract, version 1. Exact postings and position quantities are independent of engine mode.

## Authorities and dimensions

The double-entry ledger is authoritative for cash, inventory, collateral, borrowings, fees, funding, interest, premiums, realized PnL, gas, and settlement balances. Economic position state is derived from fills and lifecycle facts. Venue balances and positions are external facts used for reconciliation, not substitutes for either internal model.

Every posting carries transaction/posting IDs, event and correlation IDs, account and portfolio scope, strategy allocation where known, instrument/venue dimensions, asset, exact signed quantity, effective time, recorded time, catalog/model versions, and reversal/supersession linkage. Every transaction balances to zero **per asset and accounting boundary**. A currency conversion uses explicit paired postings; unlike assets are never netted to force balance.

## Posting rules

Posting templates are versioned and validated before use. Minimum templates include:

- Spot purchase/sale: inventory and quote cash legs, with separate fee postings.
- Derivative open/close: collateral/reservation, realized settlement PnL, and fee legs.
- Funding, borrow interest, rollover, lending, staking, and other accruals.
- Option premium, exercise, assignment, cash settlement, and physical delivery.
- Futures variation/settlement and expiry delivery.
- Collateral transfer, reservation, release, liquidation charge, insurance/deficit adjustment.
- DEX token input/output, gas, failed transaction cost, approval-related movement where applicable, and reorg reversal.

A reservation moves value between available and held subaccounts in the same asset. It does not change total assets. Reservation, partial release, fill consumption, cancellation release, and failure rollback are idempotent and cannot make held or available quantities invalid under account borrowing policy.

## Position and lots

Positions are keyed by account, instrument, and venue position mode. Netting and hedging are explicit account capabilities. Lot policy is versioned: legacy compatibility may use average cost, while FIFO/LIFO/specific-lot policies can serve accounting or tax workflows. A position report names its lot policy and never mixes policies within one derivation.

A fill first updates cumulative execution and fee allocation, then opens/increases/reduces/closes/flips the economic position. A flip atomically closes the prior exposure and opens the residual opposite quantity with a new cost basis. Reduce-only cannot increase absolute exposure. Multi-leg positions retain group allocation without hiding individual contract positions.

For a linear derivative with contract multiplier `M`, closing quantity `q` against entry price `p0` at exit price `p1` has signed native realized PnL `q * M * (p1 - p0)` for a long and the negation for a short, evaluated with exact intermediate arithmetic and instrument-owned rounding. Inverse, quanto, option, FX, and other contracts use their own versioned formulas; the linear formula is not reused by convention.

Unrealized PnL and reporting-currency values are valuation outputs, not new authoritative realized postings. Realized PnL posts in native settlement currency. Translation for reports uses an as-of conversion path and does not rewrite native entries.

## Effective time, as-of queries, and corrections

Valid/effective time answers when a fact applies economically. Recorded time answers when the system learned it. Both are retained. A backtest uses the catalog and dataset versions resolved by its manifest and only facts available by the simulated knowledge boundary. A later restatement creates a new version; it does not silently alter a prior experiment.

Live corrections append a reversal and replacement transaction linked to the original transaction. A reversal restores the affected balances before the replacement applies, even when the net report could be expressed as one difference. Replaying the same correction is idempotent.

## FX and valuation boundaries

Base, quote, settlement, collateral, account, and reporting currencies remain explicit. A conversion edge records bid/ask/mid policy, source, timestamp, freshness, and catalog version. Deterministic path selection orders by admissible policy, cost, then stable edge IDs. Missing or stale required conversion paths yield unavailable valuation and the consumer's fail-closed policy, never zero.

Portfolio, risk, and reports at one boundary consume the same immutable valuation snapshot. Lot allocation and PnL reports cite fill, valuation, ledger, and conversion identities.

## Reconciliation

Internal open orders, positions, ledger balances, reservations, fills, funding, and settlement records compare with venue facts by explicit cursor and pagination policy. Differences are `Expected`, `Recoverable`, `Unsafe`, or `Unknown`. Accepted repairs become new source/correction facts and postings. No repair edits history in place.

## Invariants and conformance

At every boundary:

- Every transaction balances per asset and accounting boundary.
- No fill or correction posts twice under the same logical identity.
- Position quantity equals the derivation from accepted fills/lifecycle facts.
- Reservations conserve value and cannot be double-spent or double-released.
- Reversals restore the exact original signed postings before replacement.
- Closed netted positions have zero residual quantity; residual rounding dust is explicit and posted to a named account.
- Native amounts and journal ordering are byte-identical across canonical, accelerated, paper, shadow, and live replay.

Golden ledgers cover spot, short/borrow, linear/inverse derivatives, partial fills and flips, multiple fee currencies, funding and negative rates, FX conversion and rollover, options exercise/assignment, corporate actions, DEX gas/reorg, liquidation, stale valuation, duplicate/corrected fills, and reconciliation repairs.

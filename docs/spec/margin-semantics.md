# Margin, collateral, and liquidation semantics

Status: normative implementation contract, version 1. Venue-reported values, internal risk estimates, and simulated values remain separately labeled.

## Inputs and authorities

A margin evaluation uses an immutable boundary containing positions, open orders, fills, ledger balances, reservations, collateral schedules, conversion edges, valuation policy, instrument contract formulas, venue/account mode, and model/catalog versions. Missing or stale required inputs make the evaluation unavailable and trigger the configured fail-closed action.

Live venue margin and liquidation facts are authoritative external observations for that venue account. Internal estimates support risk and reconciliation but do not overwrite venue facts. Simulated margin uses the selected versioned venue/policy model and is identified as simulated in every output.

## Exact valuation and collateral

Initial margin, maintenance margin, equity, available collateral, borrowed amounts, accrued charges, and liquidation buffers are exact domain values at accounting boundaries. Analytical scenario estimates may use floating point but cannot authorize an exact reservation or posting.

For each collateral asset, eligible value is derived from admissible valuation and the effective-dated haircut schedule. Cross/isolated scope and account/subaccount boundaries determine aggregation. Conversion uses the accounting conversion graph with bid/ask policy appropriate to the liability being valued. Haircuts, caps, wrong-way risk, concentration add-ons, and unavailable conversion paths are explicit components.

At minimum, the model exposes:

- Gross and net position notional by contract formula.
- Initial and maintenance requirements by position and projected open-order effect.
- Account equity and available/unavailable collateral by asset.
- Margin ratio/level with formula version and denominator-zero behavior.
- Estimated liquidation threshold and quality, where the venue/model supports it.
- Projected post-intent requirements before admission.

Cross margin aggregates only scopes authorized by the account model. Isolated margin cannot consume unrelated collateral silently. Transfer between scopes requires an explicit command/fact and ledger postings.

## Reservations and pre-trade projection

Opening and increasing intents reserve required cash, inventory, collateral, gas, and risk limits before transmission. Closing/reduce-only intents release or consume reservations according to projected position and sibling orders. Partial fills consume the executed portion and retain the working portion. Cancel, reject, expiry, and failure release only the remaining reservation.

A replace is evaluated as the atomic difference between old and new revisions under venue race semantics. Cross-strategy intents first pass allocation/netting policy, then account-level margin projection, so one strategy cannot spend collateral reserved by another.

## Funding, variation, interest, and lifecycle

Funding and interest specify rate, notional base, accrual interval, effective time, rounding, and settlement asset. Position changes inside an accrual interval follow venue/model policy and produce itemized postings. Futures variation and expiry, FX rollover/triple swap, and option exercise/assignment are lifecycle stages under event ordering, not implicit balance edits.

Liquidation eligibility uses the model's mark/index/valuation source and maintenance rule. The event-ordering boundary applies new fills, funding, and lifecycle facts in their specified stages before selecting liquidation actions. A price gap can move directly from healthy to liquidation-eligible; intermediate prices are not invented.

## Liquidation workflow

A liquidation request enters a distinct supervised workflow:

1. Freeze exposure-increasing intents in the affected scope.
2. Recheck eligibility against a fresh admissible boundary or apply the explicit stale-market emergency policy.
3. Select positions/orders according to versioned priority: cancel/release, reduce, close, transfer, or bankrupt as supported.
4. Size each action using exact contract and available-liquidity rules; partial liquidation remains partial.
5. Submit reduce-only/liquidation intents with independent risk and reconciliation tracking.
6. Apply fills, liquidation fees, insurance/deficit effects, and residual position/balance postings.
7. Continue until eligibility clears, available actions exhaust, or the workflow blocks with an operator-visible unsafe state.

A flatten or liquidation request is never treated as proof of execution. Venue rejection, disconnect, stale book, and remaining exposure remain visible. Bankruptcy, auto-deleveraging, socialized loss, insurance fund, and deficit handling are separate policy capabilities.

## Options and multi-collateral scenarios

Option margin models identify expiry, exercise style, underlying, settlement, volatility/curve scenario, and venue methodology. Physical exercise/assignment projects required underlying/cash and settlement funding before the lifecycle action where supported. Multi-leg offsets apply only under an explicit recognized spread/portfolio-margin policy.

Scenario risk may estimate losses under gaps and liquidity shocks, but it does not alter authoritative venue margin values. Risk uses both actual margin facts and scenario projections with separate thresholds.

## Conformance

Golden scenarios cover spot reservations, cross/isolated accounts, partial fills/cancel/replace races, multiple collateral assets and haircuts, missing conversion, negative funding, price gaps, partial liquidation, liquidation during disconnect, bankruptcy/deficit, futures expiry, option exercise/assignment, multi-leg margin offsets, stale marks, and reconciliation corrections. Property tests prove reservation conservation, scope isolation, no double release, idempotent recovery, and exact replay.

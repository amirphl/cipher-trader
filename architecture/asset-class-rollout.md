# Asset-class coverage and rollout plan

## Coverage levels

Every instrument family declares independent support for domain specification, reference/catalog history, raw/derived market data, accounting, valuation, risk/scenarios, simulation, research APIs, historical provider, paper/shadow, and live execution. A tagged specification or extension point does not count as implemented support.

## Initial and pilot sequence

The canonical vertical slice starts with crypto spot and perpetual/futures behavior needed for Jesse parity. FX validates calendars, multi-currency settlement and rollover. Options validate nonlinear valuation, exercise/assignment and multi-leg execution. One EVM DEX validates transaction/finality/reorg semantics after CEX accounting/OMS maturity.

## Full multi-asset extensions

Full equity support requires corporate actions, adjustments, dividends, splits, mergers, delistings, borrow/locate, short-sale rules, auctions, halts/circuit breakers, settlement calendars, and point-in-time fundamentals. Existing `CorporateActionEvent` is a reserved contract until those workflows pass.

Fixed income and rates require issuance/terms, coupons, amortization, day-count/accrual, clean/dirty price, yield/spread, curves, settlement, calls/puts/sinking schedules where supported, and credit/rate risk. Futures/options on those assets reuse generic lifecycle only where formulas and conventions match.

CFDs, forwards, swaps, funds, non-EVM chains, exotic options, and additional execution mechanisms receive distinct typed specifications, lifecycle/accounting formulas, data quality, risk/scenarios, and certification. They are not flags on spot, futures, or EVM types.

## Evidence and documentation

The public capability matrix reports each family/venue/provider independently and identifies known limitations. Historical compatibility and live certification remain separate. New family promotion requires golden lifecycle ledgers, valuation/scenario references, realistic simulation, migration/schema fixtures, and operator/user documentation before its support level changes.

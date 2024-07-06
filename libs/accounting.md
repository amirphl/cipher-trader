# `accounting` library plan

## Responsibility

Own the authoritative multi-currency double-entry ledger, accounts, postings, balances, reservations, fees, realized PnL, funding, interest, premiums, collateral, margin, gas, rollover, and settlement.

## Ledger model

Each business event creates an immutable balanced transaction with event identity, effective time, account/instrument/venue/strategy dimensions, native currency/asset, exact quantity, and reversal linkage. Derived balance caches are rebuildable from postings. Corrections use reversals/amendments, never history mutation.

## Exact arithmetic

Money, price, quantity, rates, lots, ticks, and token quantities validate scale and rounding at instrument/venue boundaries. Multiplication uses checked wider intermediates. Floating point can estimate risk or Greeks but cannot be authoritative for orders, balances, fees, PnL, margin, or token movement.

## Business coverage

Spot purchase/sale, short/margin borrowing, perpetual/future variation and realized PnL, commissions/rebates, funding, FX base/quote settlement and rollover, option premiums/exercise/assignment, and DEX token/gas flows each have named posting templates. Reservations distinguish available, held, collateral, and settled balances.

## Migration and verification

Replace balance mutations in SpotExchange/FuturesExchange and closed-trade fee/PnL calculations. Golden postings must reproduce accepted Jesse balances/fees/PnL with documented rounding conversions. Property tests require debits equal credits, reversals restore balances, retries are idempotent, reservations never double-spend, and replay reconstructs identical state.

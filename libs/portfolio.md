# `portfolio` library plan

## Responsibility

Derive economic positions and exposures from fills, settlements, market data and ledger balances. Own position lots, cost basis, realized/unrealized PnL inputs, portfolio aggregation, allocation and derivative/factor exposure aggregation. The centralized `valuation` library owns as-of price/curve policy; portfolio consumes its provenance-rich results. `portfolio_construction` separately owns desired targets, capital allocation, rebalancing and cross-strategy order netting before execution.

## Position model

Positions are keyed by account and instrument and support long, short, flat, hedged, and multi-leg scopes where venue rules allow. Lots retain quantity, price, time, fees, multiplier, and allocation provenance. Cost-basis policy is explicit. Position state does not persist itself and does not alter balances directly.

## Valuation

Valuation selects mark, index, mid, last, or model price by instrument/account policy and records price quality/time. Multi-currency values use the accounting conversion graph and report both native and reporting currencies. Missing/stale conversion paths produce explicit partial/unavailable valuation rather than zero.

## Derivatives

Perpetual/future exposure includes multiplier, settlement, leverage/margin references, funding view, and liquidation inputs. Options aggregate delta, gamma, vega, theta, and other model outputs by underlying and currency; QuantLib adapters supply analytics without becoming the portfolio model.

## Migration and verification

Cover Jesse Position, position service/store, ClosedTrade inputs, portfolio value, daily balances, leverage, marks, funding fields, liquidation/bankruptcy views, partial increase/reduce/close, and multi-route valuation. Test fill permutations, flips, lots, currency conversion, stale marks, derivatives, and reconciliation snapshots.

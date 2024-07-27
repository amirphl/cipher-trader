# FX adapter family plan

## Scope

Support spot FX through calendars, pip/lot/value-date semantics, multi-currency ledger and conversion, rollover, market data, RFQ or order-book mechanisms, and broker connectivity. QuickFIX is one adapter option under this family, not an engine dependency.

## Domain validation

Before connectivity, prove EUR/USD, USD/JPY, EUR/GBP, and AUD/NZD instruments with USD reporting, direct/inverse/triangular conversion, holidays/DST, sessions, rollover and triple swap. Broker-specific account/margin/netting/hedging rules are policies and capabilities.

## Adapter contract

Normalize quotes/trades/depth, sessions, orders/executions/rejects, balances/positions, commissions/swaps, and settlement facts. Advertise FIX/RFQ/depth/fractional-lot/client-ID/cancel-replace capabilities. Reconnect requires sequence recovery plus full business reconciliation.

## Pilot gate

Choose one broker/provider after a written protocol/product evaluation. Pass conformance simulator, demo account, paper/shadow, rollover dates, market closures, reject/cancel/fill races, reconciliation, and operational runbook before small live enablement.

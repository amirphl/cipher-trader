# KuCoin adapter plan

Cover KuCoin spot and USDT perpetual historical import through explicit product variants. Preserve page limits, intervals, symbols, time boundaries, missing data, and provider errors, including current bounded rate-limit behavior.

Live discovery documents token/passphrase authentication, server-time sync, bullet/connection lifecycle, sequence snapshot recovery, endpoint weights, client IDs, order/TIF/reduce-only support, contract multipliers, margin/position mode, funding, accounts, and reconciliation.

Tests cover signature vectors, catalog/candle pagination, rate-limit bounds, connection token expiry, sequence gaps, exact rounding, partial fills/cancel races, funding/account updates, reconnect, and idempotent reconciliation. Sandbox capability gaps are recorded rather than silently emulated.

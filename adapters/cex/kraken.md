# Kraken adapter plan

Cover Kraken Pro spot and futures/perpetual mainnet plus futures testnet as separate product variants. Preserve current historical import, supported timeframe, symbol mapping, pagination, and errors.

Live discovery records spot versus futures API/WS/auth differences, asset aliases, book checksum/sequence, rate limits, nonce/time behavior, client IDs, order capabilities, futures multipliers/margin/marks/funding, fee currencies, account models, and reconciliation queries.

Tests cover ambiguous symbols, candle range/order/gaps, pagination, malformed errors, checksums, nonce concurrency, exact precision, partial fills/cancel races, balances/positions, reconnect and full reconciliation. Shared components are extracted only after contract evidence.

# Bybit adapter plan

Cover spot, USDT perpetual, USDC perpetual, and corresponding testnets through explicit product variants. Preserve current historical import behavior while designing shared authenticated/live components only where response and lifecycle contracts truly match.

Document unified-account modes, category/symbol mapping, intervals/pagination, instrument filters, public/private WS topics and sequence semantics, auth/time window, rate limits, client IDs, order/TIF/reduce-only capabilities, position modes, marks/funding, fees, and testnet differences from frozen official specs.

Tests include provider symbol errors already exercised by Jesse, malformed responses, page limits, exact precision, gaps, reconnect/resubscribe, partial fills, cancel/replace races, account snapshots, funding, and reconciliation. Live enablement requires a sustained testnet paper/shadow comparison.

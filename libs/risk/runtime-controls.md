# Runtime risk and kill-switch submodule plan

Monitor fills, positions, ledger, market/account freshness, drawdown/loss, leverage, concentration, liquidity, Greeks, funding/rollover, queue/journal health, clock drift, and reconciliation. Thresholds include warning, soft block, and latched hard stop with hysteresis where appropriate.

Actions are explicit commands: alert, reject new exposure, cancel selected/all orders, manage existing only, flatten, pause strategy/session, or terminate. Flattening has its own risk/market-availability policy and is never assumed to succeed. Clearing a latched state requires authorized, audited conditions.

Tests inject simultaneous failures and race conditions, prove action ordering/idempotence, cover stale market/account streams, database versus journal outages, option/DEX risks, and verify telemetry. Safe-state behavior is documented per strategy class and venue.

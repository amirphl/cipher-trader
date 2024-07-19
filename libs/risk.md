# `risk` library plan

## Responsibility

Own pre-trade validation, post-trade/runtime monitoring, Global → Account → Strategy → Instrument hierarchical limits, market/account health policy, margin/factor concentration, order throttles and risk decision audit records. `risk/scenario-and-portfolio-risk` owns forward-looking VaR/expected shortfall, covariance/factor models, historical/hypothetical/reverse stress and projected multi-leg intent risk. A minimal independent kill-switch path is a separate safety component and does not depend on strategy-loop health.

## Pre-trade pipeline

Validate strategy authorization and scope, instrument/venue status, capabilities, tick/step/minimums, price collars, quantity/notional, available/reserved collateral, reduce-only truth, exposure/concentration, leverage/margin, order rate, stale data, and session health. Results are typed approve, reject, resize, or require-approval decisions; silent mutation is prohibited.

## Runtime controls

Monitor drawdown, loss, leverage, liquidity, Greeks, funding/rollover, data freshness, queue pressure, clock drift, reconciliation, and journal durability. Policy actions include alert, reject new exposure, cancel quotes/orders, manage existing only, flatten, halt strategy, or halt session. Only authorized control paths can clear latched severe states.

## Extensibility

Risk rules are composable, versioned, ordered, and declared in configuration; plugins use a narrow read-only snapshot and decision contract. Asset-specific rules extend the pipeline without venue-name branches. Every decision carries inputs/version for replay and audit.

## Verification

Property and scenario tests cover insufficient funds/margin, reduce-only oversize, cross/isolated margin, liquidation proximity, stale streams, multi-currency conversion absence, option Greek limits, DEX gas/slippage, kill-switch races, and recovery. A rule failure defaults to the configured fail-closed behavior.

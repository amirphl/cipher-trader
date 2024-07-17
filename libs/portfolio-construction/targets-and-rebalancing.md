# Target portfolios and rebalancing submodule plan

Define versioned target-position, target-weight, delta-adjustment, and executable-intent requests. Targets include scope, valuation/reporting currency, effective time, urgency, time-in-force, no-trade bands, turnover/participation limits, constraints, and source strategy/model identity.

Rebalancing projects current positions, working orders, cash, collateral, taxes/lots where enabled, costs, liquidity, and expected lifecycle events. It emits feasible demand with exact tick/step/minimum rounding and residual attribution. Constraints include long/short, gross/net, leverage, concentration, currency/factor/Greek, restricted instruments, borrow availability, settlement, and multi-leg relationships.

Support periodic/event/threshold rebalancing and explicit hold prior to expiry or data-quality failure. Every run compares current, target, projected, and post-risk portfolios. Tests cover infeasible targets, stale prices, turnover limits, partial fills, repeated idempotent runs, corporate actions, derivatives, and restart continuation.

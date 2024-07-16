# `portfolio_construction` library plan

## Responsibility

Own target-portfolio generation, strategy capital allocation, rebalancing, order-demand aggregation/netting, self-trade prevention, and strategy-attributed virtual fills. `portfolio` owns actual economic holdings; this library decides desired changes before final account risk and OMS/EMS execution.

## Pipeline

The canonical boundary evaluates:

1. Strategy signals produce instrument targets, target weights, relative adjustments, or atomic execution intents within authorized scopes.
2. Versioned capital allocation resolves shared cash, buying power, margin, risk budgets, and strategy priorities.
3. Target generation applies instrument/account constraints, current positions, open-order projections, transaction costs, liquidity, tax/lot policy, and client/mandate rules.
4. Rebalancing converts target differences into order demands with no-trade bands, minimums, rounding, urgency, and residual policy.
5. Cross-strategy aggregation nets compatible demands and reserves shared capital/margin exactly once.
6. Account-level scenario/projection and pre-trade risk validate the resulting portfolio.
7. OMS/EMS receives executable intents; partial/virtual fills allocate back to originating strategies.

Every output records source targets, allocation/netting policy and version, inputs, residual/rounding, risk projection, and provenance. The process is deterministic and replayable at the session boundary.

## Target and optimization policies

Initial policies support explicit target positions/weights, constraint-based rebalancing, and proportional budget allocation. Optional optimizer plugins can provide mean-variance, risk-parity, hierarchical risk parity, Black-Litterman, factor-neutral, and custom methods. Optimizers use analytical floating point and return diagnostics; final quantities and reservations pass exact domain validation.

An optimizer declares objective, constraints, covariance/expected-return inputs and versions, solver/tolerance, regularization, fallback, turnover/cost model, and failure conditions. Non-convergence or stale inputs fails closed or uses the declared prior-target fallback. Solver results never bypass risk.

## Netting and internal crossing

Aggregation keys include account, instrument, execution mechanism, position/margin mode, order constraints, and settlement/lifecycle compatibility. Opposite demand is netted only when policy permits and does not destroy required multi-leg atomicity, client segregation, specific lots, protective behavior, or venue restrictions.

Net venue orders retain every contributing strategy demand. Executions allocate virtual fills by stable policy such as pro-rata with exact residual handling. Gross strategy exposures remain inspectable even when net account exposure is smaller. Self-trade prevention mode is explicit: net before venue, cancel/reprice aggressor/resting orders, or permit reviewed internal crossing through a supported mechanism.

## Capital and reservations

Global → account → strategy → instrument budgets include cash, margin, gross/net exposure, loss, liquidity, and optional factor/scenario limits. Allocation, replacement, cancellation, and partial fill consume/release reservations idempotently. One strategy cannot spend another's reservation, and netting cannot release collateral before final projected risk is approved.

## Recovery and verification

Snapshots include target versions, allocation budgets, netting groups, residuals, reservations, virtual-fill cursors, and optimizer/model identities. Tests cover opposite/same-direction strategies, partial fills, revisions and cancel races, no-trade bands, multi-currency and derivatives, tax-lot constraints, self-trade modes, optimizer failure, deterministic residuals, replay, and reconciliation. Property tests prove conserved demand, exact attribution, bounded targets, and no double-spent capital.

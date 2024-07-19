# Scenario and ex-ante portfolio-risk submodule plan

## Responsibility

Own forward-looking portfolio loss, liquidity, and stress estimates alongside actual limits/health. Existing runtime risk consumes immutable scenario snapshots and projected intent results. Historical conditional VaR in analytics remains a descriptive metric and is not substituted for this service.

## Risk models

Support historical simulation, filtered/weighted historical simulation, parametric/covariance VaR and expected shortfall, and Monte Carlo portfolio risk. Factor models expose covariance, betas, specific risk, currency/sector/venue/liquidity mappings, estimation window, decay, shrinkage/regularization, and data-quality diagnostics. Derivatives use full revaluation or declared Greek/scenario approximations with error bounds.

All results identify confidence level, horizon, valuation/scenario model versions, dataset/calibration, reporting currency, sample size, missing/stale inputs, and numerical mode. Expected shortfall and tail measures disclose interpolation/aggregation and insufficient-tail-sample behavior.

## Stress catalog

Provide versioned historical and hypothetical scenarios for price gaps, volatility and correlation shocks, curve/funding/borrow moves, liquidity withdrawal and spread/depth shocks, collateral haircuts/depegs, margin changes, venue outage/default, option surface/underlying shocks, futures basis, FX conversion failure, chain congestion/reorg, and multi-factor combinations.

Scenario definitions include shocks, propagation/interpolation, holding/liquidity horizon, valuation policy, and applicable instruments. Results include PnL, margin/liquidation impact, concentration, available liquidity, and breached limits. Reverse stress searches declare objective, bounds, solver, and convergence diagnostics.

## Pre-trade and runtime integration

Pre-trade risk evaluates projected post-intent actual and stressed exposure for single, multi-leg, cross-currency, and aggregated/netted orders. Runtime monitoring recalculates at configured boundaries and on material market/account changes. Missing required valuation/covariance/scenario inputs fails closed according to limit criticality.

Scenario consumption can feed hierarchical risk budgets and portfolio construction. Actual venue margin and internal scenario estimates remain distinct. Scenario calculations may run off the session hot path over immutable snapshots, but admission uses the declared freshness boundary.

## Verification

Use known analytical portfolios, independent covariance/VaR calculations, synthetic distributions, heavy tails, autocorrelation, missing/correlated data, options/nonlinear instruments, stale inputs, multi-currency conversion, and deterministic addressable Monte Carlo. Validate stress sign/direction, conservation, worker-count invariance, restart, pre-trade projection, and risk-limit activation.

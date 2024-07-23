# Transaction-cost analysis and routing-feedback submodule plan

## Responsibility

Evaluate execution quality separately from authoritative cost posting. Accounting supplies actual charges; OMS/EMS, market data, and execution algorithms supply decision and lifecycle evidence.

## Measures

Calculate arrival/mid/decision/implementation-shortfall benchmarks, spread and effective/realized spread, price improvement, slippage, fill and completion rate, time-to-fill, rejection/cancel/replace behavior, adverse selection/markout at declared horizons, participation, impact, opportunity cost, and fee/rebate attribution. Support parent algorithm, child order, strategy, venue, route, instrument, and portfolio views.

Each measure names benchmark price availability, side/sign, exact/native versus analytical/reporting values, sampling horizon, missing-data policy, currency conversion, and formula version. Hypothetical/unfilled demand remains available for opportunity-cost analysis and is not treated as a real fill.

## Feedback artifacts

Produce versioned venue/route scorecards, latency distributions, fee-tier comparisons, calibration errors, and algorithm parameter evaluations. Scorecards include sample size, regime, confidence/uncertainty, data quality, and valid range. Routing consumes only approved artifacts and records artifact IDs per decision; online updates activate at safe boundaries with rollback.

## Verification

Use independent worked examples, multi-currency/partial-fill/multi-leg cases, missing arrival prices, canceled/unfilled orders, outliers, clock uncertainty, and corrected executions. Reconcile cost totals to ledger postings and explain any difference between accounting cost and analytical benchmark cost. Feedback promotion tests prove deterministic replay under pinned artifacts.

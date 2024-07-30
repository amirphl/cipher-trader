# Portfolio construction and execution-algorithm test plan

## Portfolio construction

Use independent worked examples for target weights/positions, no-trade bands, exact rounding/residuals, capital/margin budgets, multi-currency conversion, and rebalancing under working orders. Optimizer fixtures include known unconstrained solutions, active constraints, infeasible inputs, covariance conditioning, non-convergence, stale inputs, turnover/cost effects, and fallback.

Netting properties conserve every source demand and allocate fills/fees/PnL exactly once. Cover opposite/same-direction strategies, deterministic pro-rata residuals, partial fills/corrections, replacements and cancel races, reduce-only, multi-leg restrictions, tax-lot/client segregation, internal-crossing policy, and self-trade prevention. Prove shared reservations cannot be double-spent or prematurely released.

## Execution algorithms

Golden schedules cover TWAP/VWAP/participation across sparse volume, gaps, session breaks, DST, early close and zero-volume intervals. Shortfall/adaptive, iceberg, pegged, sniper and market-making fixtures verify price collars, tick rounding, child sizing, urgency, inventory skew, rate limits and stale/crossed books.

Smart-routing fixtures vary capabilities, health, fees, depth, latency, rejection/fill quality and deterministic ties. Multi-leg cases cover ratio/net price, partial fills, hedge timing, timeout and unwind. No fixture assumes unsupported cross-venue or native multi-leg atomicity.

Model-based tests enumerate algorithm pause/cancel/complete/fail/unwind transitions. Crash tests restart with working children and ambiguous submissions. Canonical/accelerated and local/isolated runs compare child intents and exact results.

## TCA

Independent examples verify arrival and implementation shortfall, spread capture, markouts/adverse selection, opportunity cost, fee/rebate attribution and currency conversion. Reconcile ledger costs with analytical costs and disclose benchmark differences. Routing feedback consumes only signed/versioned approved artifacts and reproduces decisions under pinned inputs.

## Recovery and performance

Snapshots restore targets, allocation versions, netting attribution, algorithm schedules, child maps, benchmarks and RNG cursors. Benchmarks measure target optimization, netting, schedule/child command and routing overhead at capacity, with exact correctness fingerprints.

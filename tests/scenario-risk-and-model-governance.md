# Scenario-risk and model-governance test plan

## Ex-ante risk

Validate covariance/factor exposure and VaR/expected shortfall against independent analytical and reference calculations. Use normal and heavy-tailed processes, autocorrelation, missing/asynchronous observations, small tail samples, nonlinear derivatives, multi-currency conversion, numerical conditioning and deterministic Monte Carlo across worker counts.

Historical/hypothetical stress fixtures verify shock direction, interpolation/propagation, full/Greek approximation error, liquidity horizons, margin/liquidation effects and combined scenarios. Reverse-stress fixtures test objective, bounds, convergence and non-convergence. Pre-trade cases compare current/projected/netted/multi-leg portfolios and activate the correct hierarchical limits.

## Model governance

Generate registry transition tests for draft, validation, approval, research-only, shadow, canary, production, suspension, rollback and retirement. Verify RBAC, immutable versions, signatures, feature/preprocessing/operator compatibility, concurrent approval and safe-boundary activation.

Champion/challenger fixtures align predictions, decisions, fills, risk and delayed outcomes at identical boundaries. Drift suites inject known feature, missingness, score, calibration, latency and outcome changes with sample-size controls. Tests prove alerts trigger configured allocation/risk/fallback behavior and that monitoring cannot replace a model silently.

Rollback and sidecar/inference outage cases preserve signed fallback compatibility and deterministic replay. Audit exports redact sensitive feature/data content while retaining model and decision provenance.

# Simulation calibration and realism-validation plan

## Purpose

Compatibility fixtures prove agreement with Jesse. Realism validation proves that simulation assumptions are supported by observed venue behavior. Promotion requires both forms of evidence, labeled separately.

## Capture program

For each certified venue/product, collect immutable, licensed, time-synchronized samples containing:

- Raw and normalized trades, quotes, books, marks, funding, and feed health.
- Order intents, risk decisions, normalized commands, send/receive timestamps, acknowledgements, rejects, cancels, replaces, and fills.
- Client/venue IDs, revisions, precision, fee tier, position/margin mode, and account-stream cursor.
- Measured clock offsets/uncertainty and network/host deployment metadata.
- Actual fees, funding, borrow/interest where applicable, settlement, and reconciliation outcomes.

Secrets and account-private exports are redacted under controlled retention. Dataset manifests link market state to order lifecycle without exposing credentials.

## Calibration artifacts

Every empirical model has a versioned artifact with venue/product/region, training and validation windows, market regimes, sample size, exclusions, feature/label definitions, parameters, error metrics, random streams, code/build identity, and valid range. Latency models segment by stage, order type, load, time, and connection. Queue models validate ahead-volume depletion, cancellation assumptions, and partial fills. Impact models identify participation, depth, regime, and extrapolation limits.

Training and evaluation windows use leakage-safe temporal splits. Calibrating and reporting on the same executions is not accepted as validation.

## Realism comparisons

Replay captured orders against the contemporaneous market stream and compare predicted versus observed eligibility, fill probability, quantity, price, queue delay, acknowledgement/cancel latency, slippage, fees, and rejected/canceled outcomes. Metrics include calibration curves and distributional error, not only aggregate PnL.

Paper, shadow, and controlled live results compare against historical expectations using the same decision boundaries. Drift reports separate market-data differences, feature/callback divergence, allocation/risk/OMS changes, routing, simulator ambiguity, and true venue execution uncertainty.

## Uncertainty and capacity reporting

When data does not determine a unique fill, results include sensitivity ranges over queue, latency, participation, impact, and cost assumptions. Capacity reports include ADV/depth participation, concentration, calibration range, and adverse-selection diagnostics. A single optimistic point backtest is insufficient for promotion.

## Governance and gates

Model changes are versioned and backward-compatible fixtures remain available. Live recalibration creates a new artifact and never mutates an existing experiment. Expired or out-of-scope calibration warns or fails validation according to run policy. Realism evidence is required for simulator fidelity promotion and execution-algorithm certification, while legacy parity remains available under its explicit compatibility label.

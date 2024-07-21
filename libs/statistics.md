# `statistics` library plan

## Responsibility

Own statistically defensible research validation and temporal sampling utilities. Numeric supplies primitives; analytics supplies descriptive trading metrics; statistics evaluates uncertainty, multiple testing and generalization.

## Capabilities

Plan bootstrap confidence intervals, probabilistic/deflated Sharpe, multiple-testing correction, White-style reality checks, purged cross-validation, embargo, rolling/anchored walk-forward, parameter stability and regime analysis. Each method states assumptions, estimator version and failure conditions.

## Verification

Use synthetic processes with known properties, published reference vectors where licensing permits and deterministic addressable RNG. Prevent train/validation/test overlap through typed temporal split objects. Advanced methods are P2, but leakage-safe split primitives are P1.

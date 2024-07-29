# ML trainer sidecar plan

## Scope

Retain compatibility with arbitrary sklearn-style estimators for training while standardizing live inference on ONNX Runtime. Support binary classification, multiclass classification, and regression reports.

## Data contract

Training inputs are immutable Parquet/Arrow datasets with feature schema, label schema, time ranges, split policy, data checksum, strategy/config digest, and leakage controls. Outputs include an ONNX model where conversion is supported, preprocessing metadata, ordered feature schema, class labels, calibration/metrics, provenance, and validation results.

## Workflow

The C++ strategy runtime records typed features and labels through `FeatureRecorder`; research exports the dataset; the sidecar trains/evaluates; an artifact validator checks shape, types, operators, determinism tolerance and inference parity; `model_governance` verifies signed provenance/approval and only then may `traderd` activate the model through `ModelInference` at a safe boundary.

Unsupported estimators remain research-only or use an explicitly isolated inference service; they are never loaded from joblib/pickle in `traderd`. Model files are untrusted input and receive provenance, size, and operator policy checks.

## Verification and sunset

Reproduce Jesse feature ordering, scaling, prediction/probability mapping, feature importance where meaningful, calibration, threshold sweeps, and classification/regression metrics. Native MLpack training becomes optional per algorithm; Python becomes removable only after required training contracts have native or interoperable replacements.

# Strategy parameters, annotations, and ML submodule plan

Parameter schemas define name, type, bounds/choices, default, units, constraints, optimization hints, and version. Parameter sets are immutable, canonicalized, digestible, and validated before strategy start. Legacy hyperparameters and DNA receive an isolated decoder.

Annotations capture candle/extra-chart lines, horizontal levels, color/style, watch lists, logs, and arbitrary typed strategy observations with size/cardinality limits. Live and backtest use one event schema; storage/API decide retention and rendering.

Feature recording enforces a stable ordered schema, timestamps, label linkage, missing-value policy, leakage boundaries, and dataset provenance. Model inference is a port with ONNX metadata validation and deterministic mapping to scalar/probability outputs. Tests cover schema drift, nonfinite values, chart trimming, serialization, parameter compatibility, and model feature order.

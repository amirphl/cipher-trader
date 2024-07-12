# Python research SDK submodule plan

Plan pybind11 bindings for dataset/alternative-data point-in-time queries, feature definitions, backtest/optimization/Monte Carlo/scenario submission, portfolio target/rebalance/optimizer experiments, execution-algorithm/TCA analysis, model-registry/drift inspection, experiment inspection and result objects. Python orchestrates and analyzes; callbacks on the engine hot path are not the default architecture.

Bindings release the GIL during native work, translate typed errors, preserve cancellation and expose Arrow/PyArrow-compatible results. The SDK is separately versioned, documented for Jupyter and tested across supported Python versions without making Python a runtime dependency of live trading.

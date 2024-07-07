# Trades, reports, and charts submodule plan

Derive completed trades from fill/lot allocations and preserve every execution, side, quantity, price, fee, timestamps, leverage, strategy, route/scope, currency, holding period, realized PnL/ROI, and provenance. Partial entries/exits and multi-leg groups remain inspectable.

Reports include positions, targets/allocation/netting attribution, orders/fills, execution algorithms/children and TCA, trades, portfolio/equity, actual/scenario risk, candles, metrics, hyperparameters, model/drift state, watch lists, logs/errors, simulation/calibration assumptions, reproducibility descriptor, sensitivity ranges and data quality. Chart series cover candles, orders/fills, trade overlays, equity/drawdown/monthly returns, targets/allocations, stress distributions and strategy annotations. Large data is referenced/streamed, not embedded indiscriminately.

Frontend rendering is primary; optional Matplot++ creates deterministic static images. Tests cover chart windowing, NaN/infinity sanitization, style/color validation, live snapshot retention, CSV/JSON/Parquet exports, safe filenames, and legacy dashboard shapes.

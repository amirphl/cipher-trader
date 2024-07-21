# Paper and shadow simulation submodule plan

Paper mode consumes real market data and clock but routes intents into simulated execution. Shadow mode consumes live market data, positions and balances, runs the normal strategy/runtime, but has no transmit-capable execution port; it records typed hypothetical orders and fills. Multiple shadow strategies may share one immutable event stream alongside production strategy A for A/B comparison.

Both modes record the same reproducibility/model metadata as backtests plus live source quality. Latency, fill, fee, funding, slippage, allocation/netting, execution-algorithm/routing, scenario/model and calibration policies are visible in reports. Shadow comparisons align by strategy decision boundary and distinguish data divergence, signals, targets/netted orders, algorithm children, PnL, actual/scenario risk, latency, routing divergence and expected execution uncertainty. Reports identify strategy/model/version and never merge hypothetical state into live accounting.

Safety tests prove no transmit-capable port is present, credentials lack trade permission where possible, restart/reconnect works, and accidental mode changes require a new session. Promotion to live requires sustained no-transmission evidence and reviewed divergence reports.

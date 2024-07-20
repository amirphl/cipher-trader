# `simulation` library plan

## Responsibility

Compose pluggable deterministic models into a `SimulationEnvironment`; do not embed assumptions in the backtest coordinator. `microstructure`, `latency` and `transaction_cost` own reusable fill/queue/impact, timing and cost models, while simulation owns their orchestration with funding, interest, margin, liquidation, calendars, option lifecycle and chains.

## Models

Initial fidelity spans OHLC, trades and L2 books, with declared downgrade/data requirements. L3 queue and agent/impact are later levels. Latency supports zero, constant, empirical and recorded timestamps; costs are itemized. Funding, margin, liquidation and sessions compose these models, and paper uses the same contracts with live inputs.

Intrabar ambiguity is explicit. Price-gap behavior, order priority, stop triggering, take-profit/stop-loss conflicts, partial fills, and market-order pricing have versioned policies. Accelerated simulation can skip a time span only when canonical side effects are provably absent.

## Future asset mechanisms

FX adds rollover/value-date/session rules. Options add expiry, exercise, assignment, settlement, and multi-leg execution assumptions. DEX adds AMM curves, pool/liquidity state, gas, mempool/latency, inclusion, replacement, revert, finality, and reorg models.

## Migration and verification

Extract Jesse backtest fill/liquidation/gap logic and spot/futures assumptions into named models. Differential tests compare canonical and accelerated paths, fast/full modes, pipeline inputs, and legacy golden fixtures. Every stochastic model records seed and version; same descriptor yields the same result.

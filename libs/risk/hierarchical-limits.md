# Hierarchical risk-limit submodule plan

Compose limits across Global → Account → Strategy → Instrument scopes, with optional venue/asset/factor dimensions. Limit types include notional, leverage, position/order size, order rate, daily loss, drawdown, open orders, concentration, Greeks, factor/covariance exposure, VaR/expected shortfall, named stress loss, liquidity/capacity, capital-allocation budget, gas and slippage.

Pre-trade evaluates projected state against every applicable node; runtime evaluates actual state/health. Precedence, aggregation currency, reset/calendar and breach hysteresis are explicit. Tests cover simultaneous limits, partial/multi-leg intents, corrections and configuration changes with provenance.

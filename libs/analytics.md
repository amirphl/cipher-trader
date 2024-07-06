# `analytics` library plan

## Responsibility

Compute completed-trade records, streaming/final equity and performance observations, drawdowns, route/parameter summaries, report DTOs, chart-series data and exports from immutable domain facts. Reporting/chart generation is off the engine hot path and may fail without stopping trading.

## Metric contracts

Specify annualization calendar, sampling cadence, risk-free/required returns, compounding, missing values, zero-variance behavior, rounding, and partial-session behavior for each metric. Required Jesse metrics include net/gross PnL, fees, win/loss counts, expectancy, Sharpe/smart Sharpe, Sortino/smart Sortino, Calmar, CAGR, Omega, Serenity, ulcer index, max drawdown/underwater period, volatility, conditional VaR, and trade distributions.

## Trades and charts

Closed trades are derived from fills/lots and retain all executions, allocations, fees, holding time, native/reporting currency, and provenance. Chart output is structured data: OHLCV, orders/fills, closed trades, equity, drawdown, monthly returns, user line/horizontal annotations, watch lists, and strategy extra panes. Frontend rendering is preferred; Matplot++ is optional for static PNG reports.

## Dependencies and boundaries

Use `numeric`, portfolio/accounting snapshots, and market data. Analytics never mutates trading state. Large results go to Parquet/files with database references. Serialization sanitizes NaN/infinity according to API schema rather than silently emitting invalid JSON.

## Verification

Freeze legacy metric/trade/chart outputs, record intentional formula corrections, use independent formula checks and edge cases, and validate deterministic exports. Benchmark large equity/trade sets. Completion requires consistency across backtest, paper, shadow, and live reports.

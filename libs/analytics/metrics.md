# Performance metrics submodule plan

Specify and calculate candle/data summaries, returns, annualization, Sharpe/smart Sharpe, Sortino/smart Sortino, autocorrelation penalty, Calmar, max drawdown, maximum underwater duration, CAGR, Omega, Serenity, ulcer index, conditional VaR, volatility, and trade aggregates.

Each metric defines sample cadence/calendar, compounding, risk-free/required return conversion, population/sample moments, missing/nonfinite handling, minimum samples, zero denominator, percent/unit representation, and incremental versus final behavior. `StreamingStatistics`-style accumulators update count, mean, variance, extrema, drawdown and other eligible metrics in O(1) state; final/batch calculations are the reference. A report embeds metric formula version.

Golden tests reproduce accepted Jesse outputs and add independent spreadsheet/formula fixtures for edge cases. Property tests cover scaling, monotonicity where applicable, and no invalid JSON values. Cross-asset sessions use calendar and currency-aware inputs rather than a global 252/365 assumption.

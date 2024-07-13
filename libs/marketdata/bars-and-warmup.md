# Bars, aggregation, and warmup submodule plan

Own OHLCV and optional VWAP/count bars, timeframe definitions, source-to-bar aggregation, forming/completed state, warmup loading, and bar-series windows. Boundaries use calendars and event availability rather than dense array indexes.

Observed gaps remain gaps. Aggregation creates a bar only for a nonempty bucket unless an explicitly named imputation model is selected. Higher-timeframe bars become available only after their close boundary; all same-time source updates are visible atomically. Warmup computes a common safe start across trading and data subscriptions and reports precise deficits.

Migrate Jesse candle service, dynamic NumPy array, source mapping, forming estimation, generated timeframes, jump handling, and sparse replay behavior. Tests cover 1m and higher bars, partial final buckets, 13-minute gaps, unequal instruments, holidays/DST, warmup/data routes, pipelines, no look-ahead, and compact SoA memory behavior.

# Option market-data submodule plan

Define option bid/ask/last/mark, underlying reference, implied volatility, delta/gamma/vega/theta/rho, open interest, volume, and chain snapshot/update events with source/time/quality. Source-provided analytics are distinguished from Jesse-calculated analytics.

Chain subscriptions resolve expiries/strikes/rights to catalog InstrumentIds and support snapshot plus incremental updates. Missing or crossed quotes, stale underlying, inconsistent IV/Greeks, and newly listed/delisted contracts are quality conditions, not silently normalized away.

Tests cover chain assembly, duplicate/unknown contracts, exact prices/quantities, stale/skewed timestamps, source versus model fields, large chains/backpressure, and snapshot recovery. Historical schema supports reproducible volatility-surface construction without embedding QuantLib types.

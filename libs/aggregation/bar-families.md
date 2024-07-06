# Bar-family aggregation submodule plan

Plan time, tick, volume, dollar, imbalance and volatility aggregators under the normative bar semantics. Each defines trigger input, exact boundary rule, OHLC/volume/count fields, partial-window policy and quality flags.

Bars are registered as derived dataset schemas with aggregator versions. Golden fixtures verify live incremental results equal historical batch results, including sparse streams and session/calendar boundaries.

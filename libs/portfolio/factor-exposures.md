# Factor and exposure submodule plan

Compute gross/net, currency, asset, venue and future sector/beta exposures plus derivative delta/vega and related Greeks from one valuation boundary. Factors are typed/versioned definitions with mappings supplied by reference data.

Risk consumes immutable exposure snapshots and can limit hierarchy nodes. Tests cover offsets, cross-currency conversion, options, missing factor mappings, stale valuation and portfolio aggregation. Reports and pre-trade projections must use the same definitions.

# Derivatives portfolio submodule plan

Represent future/perpetual and option portfolio views without collapsing contracts into spot positions. Aggregate expiry buckets, underlyings, settlement currencies, funding, basis, and option Greeks.

Pricing/Greek model results include model/input/curve/surface versions, timestamp, quality, and scenario assumptions. QuantLib adapters calculate analytics, but portfolio owns positions and aggregation. Multi-leg group metadata supports spreads/straddles/condors/calendars without assuming atomic execution.

Tests cover multipliers, inverse/linear settlement where supported, expiry/exercise/assignment, cash/physical settlement, Greek aggregation/sign, stale/missing vol surfaces, and multi-leg partial execution. This submodule is dormant but structurally present before the options pilot.

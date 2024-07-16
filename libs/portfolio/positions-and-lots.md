# Positions and lots submodule plan

Derive account/instrument positions from immutable fills and lifecycle events using explicit netting/hedging and cost-basis policy. Lots retain exact quantity/price, multiplier, fees, time, strategy allocation, and settlement state.

Operations include open, increase, reduce, close, flip, transfer/allocation, exercise/assignment, and reconciliation correction through events. Position reads expose direction, entry/cost basis, quantity, realized/unrealized view inputs, and lifecycle without directly charging balances.

Port Jesse Position and position service behavior with golden tests for long/short, partial increases/reductions, close via reduce, flips, minimums, leverage views, and events/hooks. Property tests prove quantity conservation and fill-order policy.

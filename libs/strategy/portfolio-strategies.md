# Portfolio-level strategy submodule plan

Make strategy identity independent of instrument and route. One strategy may subscribe to many spot, FX, derivative and option instruments across venues, observe an atomic multi-instrument boundary and emit coordinated single/multi-leg intents.

Context exposes portfolio, target/allocation, valuation, factor/exposure and actual/scenario risk views without mutable global state. Route scopes describe subscriptions and execution capabilities, not isolated strategy instances. Strategies may emit coordinated targets or intents; central netting preserves their gross attribution. Tests cover pairs, cross-venue arbitrage, delta hedging, market-neutral baskets, opposite strategies, capital contention and partial multi-leg outcomes.

# Transaction-cost models and ledger submodule plan

Resolve effective-dated fee/rate schedules, combine observed and modeled components and emit immutable cost facts keyed to order/fill/transaction. Pre-trade estimates and post-trade actuals are distinct with variance diagnostics.

Custom models use the plugin/SDK boundary and declare required fields/fidelity. Tests cover schedule changes, partial fills, multi-leg allocation, corrections and replay. Ledger export supports per-trade, strategy, venue, currency and portfolio aggregation.

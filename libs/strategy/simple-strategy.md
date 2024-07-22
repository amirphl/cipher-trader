# `SimpleStrategy` compatibility submodule plan

Provide Jesse-like entry/exit ergonomics over the advanced API: long/short predicates, filters, entry builders, cancellation predicates, position updates, take-profit/stop-loss declarations, and lifecycle hooks.

Specify exact behavior for tuple/list order declarations, multiple orders, automatic market/limit/stop choice, quantity/price normalization, protective-order sizing, replace/cancel behavior, position flips, state reset, before/after/update-chart ordering, route callbacks, and termination hooks. Unsupported legacy ambiguity yields an actionable validation error.

Golden tests map the existing test strategies and parent-strategy cases for spot, futures cross/isolated, partial fills, fees, gaps, and multiple routes. Completion requires familiar ergonomics without any mutable global state or one-symbol architecture constraint.

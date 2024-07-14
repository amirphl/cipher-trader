# Profiling instrumentation submodule plan

Provide compile-time optional Tracy zones and allocation/lock annotations for network receive, decode/normalize, event queue, strategy callback, indicator update, risk check, order encode and backtest step. Release profiles can compile instrumentation out completely.

Zone names and nesting are centrally registered and exclude secret/high-cardinality values. Benchmarks quantify disabled/enabled overhead. Build isolation keeps Tracy optional and private; profiling output never changes deterministic state or blocks the session.

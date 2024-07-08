# Live-feed quality submodule plan

Evaluate monotonic sequences/timestamps, freshness, duplicate identity, price/quantity bounds, book consistency and reference-data agreement incrementally. Rules operate within bounded time and memory and publish `FeedHealth` evidence.

Policy is event-class-specific: fills are deduplicated but never dropped silently; book gaps trigger reconstruction; stale critical feeds can block new risk. Tests cover threshold hysteresis, recovery, burst load and multiple simultaneous faults.

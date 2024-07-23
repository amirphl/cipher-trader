# `time` library plan

## Responsibility

Own trading timestamp domains, clock interfaces, timezone/calendar conversion primitives, clock synchronization estimates and timestamp-quality metadata. `core/time` retains only dependency-free duration/instant value types during migration; all venue/session time policy moves here.

## Boundaries and interactions

The library consumes system, monotonic, venue and optional kernel/NIC clock samples. It publishes typed timestamps and uncertainty/health views to market data, engine, journal and observability without depending on them. Simulation injects a deterministic clock; no domain library reads host time directly.

## Delivery and proof

First establish four-timestamp types and conversion rules, then synchronization and health. Verify overflow, wall-clock jumps, DST/tzdb changes, venue offset drift and recorded replay. Completion requires every timestamp field to name its clock domain and all conversions to be explicit and testable.

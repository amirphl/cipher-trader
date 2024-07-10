# Execution-algorithm submodule plan

## Responsibility

Provide crash-safe, deterministic, stateful algorithms between approved portfolio/order intents and EMS venue commands. Algorithms consume immutable market/account boundaries and produce versioned child intents; they never bypass allocation, risk, OMS, or reconciliation.

## Initial catalog

- TWAP and interval slicing with calendar/session and catch-up policy.
- VWAP with historical/real-time volume-curve version and deviation limits.
- Percentage-of-volume with participation caps, volume quality, and min/max child size.
- Implementation-shortfall/adaptive scheduling with arrival benchmark, urgency, spread, impact, and risk constraints.
- Iceberg/reserve display quantity and refresh/randomization policy using addressable streams.
- Pegged/passive/aggressive limit pricing with tick rounding, collars, repricing, and stale-book controls.
- Sniper/liquidity-taking only under explicit price/depth/participation bounds.
- Market-making quote pairs with inventory skew, quote width, cancel/replace throttles, and kill behavior.

Multi-leg algorithms add leg sequencing, ratio/net-price constraints, hedge timing, timeout, residual exposure, and unwind. Smart order routing selects eligible venues using capability, health, fees/rebates, depth, latency, rejection/fill quality, and allocation policy; deterministic ties use stable venue IDs. Cross-venue atomicity is never assumed.

## Common state machine

Algorithm states include created, validating, scheduled, running, paused, completing, canceling, unwinding, completed, failed, and canceled. State records parent/group ID, algorithm/version/parameters, schedule/cursor, working children, cumulative quantity/cost, benchmark, venue allocations, RNG cursor, and last journal sequence.

Pause, cancel, replace, stale data, venue loss, and restart have explicit child-order behavior. A completed schedule is not considered filled until OMS truth confirms terminal children. Algorithms cannot retry ambiguous child submission blindly.

## TCA feedback and simulation

Algorithms run in canonical historical, paper, shadow, and live compositions using the same semantics. Simulated behavior declares fill/queue/latency/impact fidelity and calibration. Live TCA updates eligible routing/model artifacts only through versioned offline or reviewed online promotion; an algorithm cannot silently self-change during a run.

Tests cover schedules across gaps/sessions/DST, sparse/zero volume, partial/rejected fills, overfill, cancel races, stale/crossed books, rate limits, multi-venue divergence, multi-leg unwind, crash/restart, deterministic replay, and canonical/accelerated parity. Benchmarks measure scheduling/child-command overhead without changing callback boundaries.

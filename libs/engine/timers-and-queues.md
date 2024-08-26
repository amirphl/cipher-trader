# Timers, scheduling, and bounded queues submodule plan

Define deterministic timer registration/cancel/reschedule, real and simulated scheduling, equal-time order, recurring calendar timers, and restored timers after snapshot. Strategy timers use handles and cannot access Tokio directly.

Every queue declares producer/consumer, event classes, capacity in items/bytes, backpressure, overflow action, shutdown/drain behavior, and metrics. Execution/account events are lossless; coalescing is limited to explicitly replaceable observations such as selected snapshots. Unbounded queues are forbidden.

Tests cover timer ties, cancellation races, wall-clock jumps, accelerated replay crossings, queue saturation, priority starvation, spill/fail-closed behavior, and shutdown. TSan and long-running soak tests gate completion.

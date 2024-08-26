# Core time compatibility submodule plan

During extraction, retain dependency-free instant/duration storage and compatibility aliases here. The dedicated `libs/time` library owns exchange/gateway/normalized/local-receive timestamp domains, real/simulated clock ports, synchronization health, timezone compatibility and canonical conversions. New domain code depends on that owner rather than expanding core.

Real clock combines wall time for records with monotonic time for deadlines. Simulated clock advances only through ordered engine events, supports deterministic timers, and cannot be queried from wall-clock APIs. Public APIs use project-owned timestamp domains with `std::time`, `chrono`, and `chrono-tz` hidden behind checked conversion ports when needed; the timezone database version becomes reproducibility metadata.

Specify leap-second stance, sub-millisecond precision, overflow range, DST gaps/folds, session-boundary conversion, and parsing formats. Tests cover epoch/negative/far-future values, DST transitions, holidays via instrument calendars, wall-clock jumps, monotonic deadlines, timer ties, and cross-platform tzdb parity. Completion requires no direct system-clock call in strategy, simulation, or deterministic research code.

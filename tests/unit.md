# Unit test package plan

Each library owns fast colocated tests for its public behavior and internal algorithms. Rust's built-in test harness is standard; trait-based test doubles are limited to true ports such as clocks, venues, repositories, signers, transports, and sinks.

Coverage includes strong types and errors; exact arithmetic; contracts/calendars; normalization/books/bars; sequencing/watermarks/timers; strategy facade; order/OMS transitions; portfolio targets/allocation/netting; execution algorithms/TCA; positions/valuation; ledger/margin; scenario risk; simulation/calibration; indicators/numeric kernels; metrics; research/model governance; alternative-data bitemporal queries; schemas/repositories/compaction; transport policies; auth; API DTOs; distributed scheduling; and plugin ABI helpers.

Tests name business behavior, include invalid and boundary cases, avoid wall-clock/network/global state, and use builders with explicit defaults. Assertions on exact accounting and state machines are exact; floating tolerances are justified per algorithm. Completion requires every public contract and error path represented, with mutation/coverage reports used as guidance rather than a substitute for scenario quality.

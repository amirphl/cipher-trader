# Quality attributes and budgets plan

## Correctness

Strong types, exact accounting, balanced ledger postings, validated state machines, immutable facts, explicit rounding, and invariant/property tests are mandatory. A fill, fee, funding charge, exercise, assignment, settlement, or gas payment must trace to journal and ledger records. Target demands, allocation/netting decisions, virtual fills, execution-algorithm children and scenario-risk decisions likewise preserve complete causation and exact attribution.

## Determinism

Identical build, resolved configuration, immutable dataset/reference catalog, strategy, semantics/model versions and addressable RNG keys produce identical canonical results. Accelerated research, scalar/SIMD paths and different worker counts must demonstrate field-class-specific observational equivalence before activation.

## Reliability and recoverability

Execution facts are processed, durably recoverable, or reconciled. Stable logical IDs make retries idempotent. Recovery combines snapshot, journal, and venue truth. Queues are bounded and overload is visible.

## Security

Least-privilege credentials, signer isolation, safe defaults, authenticated control APIs, audited dependencies, memory sanitizers, fuzzing, and redaction are release requirements.

## Performance

Budgets are tier/profile specific and measured for events/bytes per second, allocations/event, cache misses, memory/session, startup, strategy/dispatch p50/p95/p99, submit/ack latency, queue depth and research throughput. There are no database, filesystem, Python, generic JSON DOM or blocking locks/network calls on the session hot path; async durability/telemetry has explicit backpressure policy.

## Portability

The supported baseline is Rust 1.100.0 using edition 2024 on Ubuntu, Arch, and macOS. `rust-toolchain.toml` selects rustfmt and Clippy, `Cargo.lock` pins dependencies, and CI verifies equivalent behavior across supported targets. Optional nightly-only capabilities are confined to sanitizer and fuzz jobs.

## Maintainability and extensibility

Every public type and invariant has one owner. Capabilities replace venue-name conditionals. Versioned schemas and ABI contracts provide evolution paths. ADRs explain decisions with long-lived consequences.

## Operability

Health/readiness is multi-dimensional. Logs, metrics, traces, audit records, kill switches, reconciliation views, backup/failover/RTO/RPO evidence, model/scenario health, data-compaction debt and config validation let operators understand and safely control the system without attaching a debugger. `apps/dashboard` and CLI expose the same authenticated workflows and never infer command success from request acceptance.

## Acceptance method

Each module plan converts these attributes into concrete tests and budgets. A module is not complete because it compiles; it is complete only after contracts, negative cases, operational telemetry, compatibility evidence, and failure behavior pass.

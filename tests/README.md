# Test architecture plan

Testing is the migration control system, not a final phase. The Python Jesse baseline becomes a behavioral oracle through frozen fixtures; Rust domain correctness additionally uses model, property, fault, fuzz, sanitizer, recovery, and performance evidence.

| Package | Scope |
| --- | --- |
| `unit` | Pure value, algorithm, state-machine, repository mapping, and adapter parser tests |
| `integration` | Multiple libraries plus real PostgreSQL/files/local protocol simulators |
| `parity` | Python-versus-Rust golden behavior and numerical vectors |
| `property` | Invariants over generated event/order/accounting/market-data sequences |
| `fuzz-security` | Untrusted parsers, ABI, state machines, serialization, and memory safety |
| `recovery-chaos` | Crash boundaries, outages, reconnect, reconciliation, and durability |
| `end-to-end` | CLI/API/process/dashboard-compatible workflows and live testnet certification |
| `fixtures` | Versioned, immutable, licensed datasets and expected outcomes |
| `mode-parity` | Canonical/accelerated and historical/paper/shadow/live semantic drift |
| `state-machine-models` | Transition-table generation, adversarial sequences and formal-model seam |
| `statistical-validation` | Research-method reference results and leakage-safe temporal splits |
| `portfolio-and-execution` | Targets, capital allocation/netting, optimizers, execution algorithms, routing and TCA |
| `scenario-risk-and-model-governance` | Ex-ante/tail/stress risk and model lifecycle, drift, promotion and rollback |
| `data-platform-and-point-in-time` | Bitemporal alternative data, ingest/compaction, object storage and distributed locality |
| `frontend-and-operator-workflows` | Operational/research UI, destructive commands, runbooks and failover drills |

Tests use deterministic clocks and random streams. Any fixture tied to a source dependency records its exact version. Expensive suites may run on staged schedules, but the complete matrix gates releases.

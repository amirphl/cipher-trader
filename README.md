# Cipher Trader Rust platform

Cipher Trader is a Rust-native, extensible multi-asset trading and research platform. This repository contains its implemented foundation, architecture, migration plans, frozen schemas, compatibility fixtures, and delivery evidence. The pinned external Jesse checkout remains the behavioral oracle and migration inventory; it is not the target design.

`plan.md` is the base architectural authority. `extra.md` is the quantitative-platform requirements addendum. `third-party.md` is the dependency authority. ADR-0006 records the Rust-native implementation decision.

## Reading order

1. `architecture/system.md` defines the system shape and invariants.
2. `architecture/boundaries.md` defines Cargo package boundaries and ownership.
3. `architecture/events-and-determinism.md` defines common runtime semantics.
4. `architecture/baseline.md` identifies the exact planning and Jesse inputs.
5. `architecture/source-coverage.md` maps every legacy package to a target owner.
6. `libs/README.md` indexes the domain libraries.
7. `apps/README.md`, `adapters/README.md`, and `sidecars/README.md` cover deployables and external integration.
8. `tests/README.md` and `delivery/README.md` define proof and sequencing.
9. `architecture/extra-feature-matrix.md` traces `extra.md` requirements to owners and verification surfaces.
10. `architecture/implementation-gap-matrix.md` tracks professional-platform requirements and proof.
11. `delivery/implementation-order.md` and `delivery/first-vertical-slice.md` define dependency-ordered delivery.

## Repository areas

| Area | Purpose |
| --- | --- |
| `apps` | Thin executable composition roots for the CLI, live engine, research coordinator, and control API |
| `libs` | Reusable Rust libraries with enforced one-way Cargo dependencies |
| `adapters` | Venue, provider, protocol, and notification integrations |
| `sidecars` | Temporary process-isolated Python compatibility services for MCP, Optuna, and sklearn training |
| `tests` | Python tooling/integration tests, external Cargo consumer, fixtures, and verification plans |
| `benchmarks` | Criterion foundation benchmarks |
| `fuzz` | Separate cargo-fuzz package for untrusted parsers |
| `delivery` | Build, CI, packaging, migration, release, and governance plans |

## Non-negotiable decisions

- One formal trading-semantics specification governs canonical and accelerated implementations; differential parity is a release invariant.
- Market data is tick/quote/order-book first; every bar family is a versioned derived dataset.
- Each trading session has one authoritative state-writing event loop.
- Instrument, venue, and execution mechanism are independent concepts.
- Money, price, quantity, fees, balances, and token amounts use exact scaled representations; floating point is limited to analytics.
- Runtime domain objects are not persistence records, and no global mutable store/router/configuration exists.
- Execution events cannot be silently lost; live recovery combines journal replay, snapshots, and venue reconciliation.
- Public third-party plugins use a versioned C ABI with a Rust ownership-safe wrapper, never an exposed Rust ABI.
- Behavioral parity requires frozen fixtures and explicit compatibility decisions.
- Simulation realism requires out-of-sample calibration and disclosed sensitivity ranges.
- Strict and low-latency durability are separate typed profiles.

## Rust development

Production implementation uses Rust edition 2024 and the pinned toolchain in `rust-toolchain.toml`. Python 3.10+ is limited to the external reference oracle and repository stdlib tooling. Cargo.lock is committed for reproducible builds.

```bash
./tools/bootstrap.sh --check-only
cargo fetch --locked
cargo build --workspace --locked
cargo test --workspace --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
./target/debug/cipher doctor --output json
```

Run the external consumer and frozen reference checks:

```bash
cargo run --manifest-path tests/consumer/Cargo.toml --locked
python3 -m unittest discover -s tests -p 'test_*.py' -v
python3 tools/foundation_vectors.py verify --decimal tests/fixtures/foundation/numeric/v1/decimal.json
python3 tools/foundation_vectors.py verify --rng tests/fixtures/foundation/rng/v1/philox.json
python3 tools/schema_conformance.py --schemas schemas/foundation/v1 --fixtures tests/fixtures/foundation/compatibility/v1
```

Benchmarks and fuzzing:

```bash
cargo bench -p cipher-benchmarks --bench foundation --locked -- --test
cargo install cargo-fuzz --version 0.13.2 --locked
CARGO_BUILD_LOCKED=true cargo fuzz run id -- -runs=100
CARGO_BUILD_LOCKED=true cargo fuzz run decimal -- -runs=100
CARGO_BUILD_LOCKED=true cargo fuzz run timestamp -- -runs=100
```

Fuzz execution uses the pinned nightly toolchain documented in CI because Rust sanitizers require nightly. The checked-in fuzz package also builds with the stable toolchain for source validation.

## Reference oracle

The oracle requires a compatible pre-provisioned Python environment and the exact clean checkout in `architecture/baseline.md`. It never installs dependencies or modifies that checkout:

```bash
CIPHER_REFERENCE_PYTHON_MODULE=jesse python3 tools/cipher_oracle.py probe --reference-root ../jesse
CIPHER_REFERENCE_PYTHON_MODULE=jesse python3 tools/cipher_oracle.py generate --reference-root ../jesse --output tests/fixtures/legacy/test_on_close_position/v1
CIPHER_REFERENCE_PYTHON_MODULE=jesse python3 tools/cipher_oracle.py verify --reference-root ../jesse --output tests/fixtures/legacy/test_on_close_position/v1
```

## Documentation contract

Every module plan states scope, boundaries, owned concepts, dependencies, interactions, migration coverage, implementation sequence, verification, and completion criteria. Accepted ADRs take precedence, followed by `extra.md`, `plan.md`, `third-party.md`, normative specifications, architecture plans, and module plans. Historical C++ records are labeled superseded and do not describe the current implementation.

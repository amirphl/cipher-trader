# Exact foundations operator and developer runbook

## Locked build and consumer gate

Use the Rust 1.100.0 toolchain and committed `Cargo.lock`. A missing lockfile or unavailable crate source is a dependency-supply blocker, not permission to update dependencies implicitly for promotion evidence.

```sh
cargo fetch --locked
cargo build --workspace --locked
cargo test --workspace --locked
cargo run -p cipher -- doctor --output json
cargo run --manifest-path tests/consumer/Cargo.toml --locked
```

Consumer failures indicate a public API or dependency-boundary problem. Inspect `tests/consumer/Cargo.toml` and the crate's exported `src/lib.rs` API before changing module visibility.

## Canonical vectors and compatibility corpus

```sh
python3 tools/foundation_vectors.py verify --decimal tests/fixtures/foundation/numeric/v1/decimal.json
python3 tools/foundation_vectors.py verify --rng tests/fixtures/foundation/rng/v1/philox.json
python3 tools/schema_conformance.py --schemas schemas/foundation/v1 --fixtures tests/fixtures/foundation/compatibility/v1
```

Generation is an explicit review action, never a repair step for failed verification. Review arithmetic/RNG algorithm changes, schema IDs, field numbers, owners, compatibility additions, and fixture SHA-256 values independently. A digest mismatch after a code-only refactor means canonical encoding changed; revert it or version the schema and rerun downstream parity gates.

## Quality, sanitizer, fuzz, coverage, and benchmark commands

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo install cargo-llvm-cov --locked
cargo llvm-cov --workspace --locked --lcov --output-path build/lcov.info
cargo bench -p cipher-benchmarks --bench foundation --locked -- --test
```

Use the pinned nightly toolchain for sanitizers and fuzzing, as shown in `.github/workflows/ci.yml`:

```sh
cargo install cargo-fuzz --version 0.13.2 --locked
CARGO_BUILD_LOCKED=true cargo fuzz run id -- -runs=100
CARGO_BUILD_LOCKED=true cargo fuzz run decimal -- -runs=100
CARGO_BUILD_LOCKED=true cargo fuzz run timestamp -- -runs=100
```

On a fuzz failure, preserve the artifact under `fuzz/artifacts/` and replay it with `cargo fuzz run <target> <artifact>`. Add a Rust regression test before closing the issue. Benchmark smoke establishes reproducibility; IP-02 has no vector specialization to optimize.

## Time, numeric, RNG, and authentication incidents

- **Clock uncertainty or stale conversion:** quarantine the sample, inspect source/target units and host/boot IDs, and retain original ticks plus uncertainty. Never overwrite raw facts or clamp negative durations.
- **Exact overflow/invalid scale:** stop the authoritative operation. Rescale explicitly with a named rounding policy; never saturate, use binary floating point, or drop residual dust.
- **RNG divergence:** compare generator/transform versions, canonical root seed/experiment/trial/label, and logical index. Worker count and cursor schedule do not change a surviving draw identity.
- **Signature mismatch:** reject the artifact and verify domain, key identifier, canonical payload digest, and constant-time comparison path. HMAC authenticates shared-secret artifacts; it is not an asymmetric release signature.
- **Secret exposure:** treat logs as compromised, rotate the credential through its owner runbook, and add a redaction regression before reuse. Zeroization limits retained owned storage but cannot control external copies, allocator history, or core dumps.

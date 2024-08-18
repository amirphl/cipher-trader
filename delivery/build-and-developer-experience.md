# Build and developer experience

Cipher Trader production code uses Rust edition 2024. `rust-toolchain.toml` pins Rust 1.100.0 with rustfmt and Clippy, and the committed `Cargo.lock` pins direct and transitive dependencies. Python 3.10+ remains required for the Jesse oracle and repository stdlib tools. Shell is limited to the diagnostic bootstrap entry point and YAML to CI/configuration.

## Prerequisites

Install Rust through `rustup` and Python through the platform's supported package manager. `./tools/bootstrap.sh --check-only` diagnoses Rust, Cargo, rustfmt, Clippy, and Python without installing packages or modifying the host.

```sh
rustup toolchain install 1.100.0 --profile minimal --component rustfmt,clippy
rustup default 1.100.0
./tools/bootstrap.sh --check-only
```

## Daily development

```sh
cargo fetch --locked
cargo build --workspace --locked
cargo test --workspace --locked
cargo fmt --all
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run -p cipher -- doctor --output json
```

Release builds use thin LTO through the root Cargo profile:

```sh
cargo build --workspace --release --locked
./target/release/cipher version
```

Every library owns its public `src/lib.rs` surface and colocated `tests/`. Cargo rejects dependency cycles. Editor integration uses rust-analyzer with the root workspace; no generated compile-command database is needed.

## Quality workflows

- Formatting: `cargo fmt --all --check`.
- Linting: `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Coverage: `cargo llvm-cov --workspace --locked --lcov --output-path build/lcov.info` after `cargo install cargo-llvm-cov --version 0.9.4 --locked`.
- AddressSanitizer: run the pinned nightly command from `.github/workflows/ci.yml` on a supported Linux target.
- Benchmarks: `cargo bench -p cipher-benchmarks --bench foundation --locked -- --test`; omit `--test` for measurement runs.
- Fuzzing: install cargo-fuzz and run each target with `CARGO_BUILD_LOCKED=true cargo fuzz run <target> -- -runs=100` under the documented nightly toolchain.

## Packaging and dependency evidence

`tests/consumer` is a separate Cargo workspace that depends on the public path crates and makes real build-info and logging calls. It replaces the former install-tree consumer:

```sh
cargo run --manifest-path tests/consumer/Cargo.toml --locked
cargo metadata --format-version 1 --locked > build/cargo-graph.json
python3 tools/dependency_evidence.py --graph build/cargo-graph.json --toolchain "$(rustc --version)" --output-dir build/evidence
```

The resulting dependency graph, CycloneDX SBOM, license inventory, and provenance records use Cargo package identities. Dependency updates require review, tests, license/security checks, and an intentional lockfile change.

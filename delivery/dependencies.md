# Dependency management

## Policy

Cargo resolves the Rust workspace and `Cargo.lock` pins every direct and transitive package. `rust-toolchain.toml` pins Rust 1.100.0, rustfmt, and Clippy. Every dependency needs an owner, purpose, locked version, source, checksum, license, transitive inventory, security policy, platform support, update cadence, and hot-path classification.

CI uses `cargo fetch --locked`, `cargo build --workspace --locked`, `cargo test --workspace --locked`, and `cargo metadata --format-version 1 --locked`. A build that changes the lockfile fails rather than silently selecting new packages.

## Approved roles

The current foundation uses Clap, Serde/serde_json, RustCrypto SHA-256/HMAC, subtle, zeroize, Criterion, and libfuzzer-sys through cargo-fuzz. Future module selections follow `third-party.md`: Tokio, reqwest, tokio-tungstenite, Axum, sqlx, arrow-rs/parquet, DuckDB bindings, ndarray/nalgebra/statrs, RustCrypto/ring/rustls, jsonwebtoken, rmp-serde, comfy-table, Rayon, PyO3, and `ort` are role candidates rather than blanket authorization to add every crate.

Use Rust iterators and project-owned types instead of pydash/fnc-style packages. Remove Uvicorn, wsaccel, statsmodels, joblib in native artifacts, duplicate ECDSA stacks, and ORM/domain coupling. Retain Optuna, official MCP SDK, and arbitrary sklearn training only in isolated temporary Python sidecars. Python is never embedded in `traderd`.

## FFI and native dependencies

DuckDB, ONNX Runtime, QuickFIX, QuantLib, Aeron, and similar native libraries require an ADR when no Rust implementation meets the contract. The adapter must pin the upstream version, wrap ownership safely, keep native types behind the boundary, and run platform/ABI/sanitizer tests. Language-neutral C interfaces and third-party implementation languages do not change the Rust-only production source policy.

## Extension candidates

Portable SIMD, profiling, alternate allocators, distributed transport, object storage, GPU execution, and frontend packages require measured justification and owning ADRs. Scalar/native, system-allocator, and in-process paths remain available for differential verification. No extension becomes a universal dependency because a trait or feature seam exists.

## Evidence

Generate supply-chain artifacts from locked Cargo metadata:

```sh
cargo metadata --format-version 1 --locked > build/cargo-graph.json
python3 tools/dependency_evidence.py --graph build/cargo-graph.json --toolchain "$(rustc --version)" --output-dir build/evidence
```

The tool validates package and resolve-node identities, licenses, and dependency edges. It emits a deterministic dependency graph, CycloneDX 1.6 SBOM with `pkg:cargo` URLs, license inventory, and provenance containing the actual Rust toolchain and graph SHA-256.

## Updates

No convenience crate is added merely to imitate a Python API. Updates intentionally change `Cargo.lock` and run unit, integration, parity, fuzz, license, and performance gates. Timezone, numerical-reference, crypto, network, storage-format, and FFI changes require additional domain review. Historical Conan lockfile generation failures remain in old evidence only and are not current Cargo supply-chain status.

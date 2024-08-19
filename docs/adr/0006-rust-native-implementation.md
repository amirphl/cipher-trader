# ADR-0006: Rust-native implementation and Cargo build

Status: Accepted

## Context

Cipher Trader's initial foundation was implemented in C++23 with CMake and Conan, while the target architecture and delivery plans assumed the same stack. The project has decided to migrate all production implementation and active documentation to Rust. The implemented surface is small, the frozen schemas and behavioral fixtures are independent of C++, and a transitional production FFI layer would add avoidable ownership and ABI complexity.

The external Jesse checkout remains the behavioral oracle. Repository-owned Python tools remain stdlib Python, and temporary Optuna, sklearn-training, and MCP sidecars remain isolated compatibility services. The public plugin boundary remains a versioned C ABI because a Rust ABI is not stable across compilers.

## Decision

Use Rust edition 2024 with a pinned Rust 1.100.0 toolchain and a committed Cargo lockfile. Each implemented `libs/<module>` directory and `apps/cipher` is a Cargo package with colocated Rust tests. Cargo's package graph enforces dependency direction. Existing foundational crates forbid unsafe code; future plugin and FFI packages require narrowly scoped review exceptions.

Replace C++ tests with Rust tests, Google Benchmark with Criterion, direct libFuzzer targets with cargo-fuzz, clang-format with rustfmt, clang-tidy with Clippy, and CMake install-tree checks with an external Cargo consumer. Generate dependency graph, CycloneDX SBOM, license, and provenance evidence from locked `cargo metadata` output.

Use reviewed crates for CLI parsing, JSON, cryptographic primitives, and secret zeroization. Keep frozen exact-decimal, canonical encoding, Philox, schema, event, and artifact behavior unchanged. `cipher doctor` uses `cipher-doctor/2`, with `build.compiler` reporting `rustc`, `build.rust_edition` reporting 2024, and no C++ standard field.

Rewrite all active architecture, module, adapter, test, delivery, and runbook documentation for Rust. Historical C++ documents and evidence are labeled superseded without changing their recorded results.

## Consequences

Developers use Cargo rather than CMake/Conan, and CI requires the pinned Rust toolchain and lockfile. Existing C++ CI run IDs do not establish Rust gate evidence. Domain and schema fixtures retain their identities, while language-specific native APIs and doctor schema 1 consumers require migration.

Rust remains the only production implementation language. Language-neutral C ABI contracts and reviewed third-party native libraries may still appear behind Rust wrappers. Python never becomes a `traderd` runtime dependency.

## Verification

Require locked workspace builds/tests, rustfmt, Clippy with warnings denied, Python tooling/integration tests, unchanged foundation vectors and schemas, doctor schema 2 workflows, an external Cargo consumer, Criterion benchmark smoke, cargo-fuzz smoke, and Cargo-derived supply-chain artifacts. New remote CI evidence and owner review are required before promotion.

Verification evidence: `delivery/evidence/rust-migration.md`.

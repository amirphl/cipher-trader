# Rust migration evidence

Date: 2026-12-16
Status: **Local migration evidence ready; remote CI and owner review pending**

This is the current Rust record. The C++ results in `ip-00-ip-01.md` and `ip-02.md` are historical and do not promote this migration.

## Implemented surface

- Cargo workspace using Rust 1.100.0 and edition 2024, with committed root, fuzz, and external-consumer lockfiles.
- `cipher-core`: typed IDs/errors, cancellation, fixed-capacity containers, canonical codec, SHA-256, build metadata, and canonical redacted configuration.
- `cipher-time`: typed timestamp domains, checked conversion, real/simulated/monotonic clocks, and UTC civil conversion.
- `cipher-numeric`: checked exact decimal arithmetic and analytical statistics/DSP kernels.
- `cipher-rng`: Philox4x32-10, addressable streams, and frozen distribution transforms.
- `cipher-simd`: scalar kernels and cached safe CPU detection/dispatch policy.
- `cipher-security`: zeroizing redacted secrets and domain-separated HMAC-SHA-256 with constant-time verification.
- `cipher-event`: canonical event envelopes and bounded schema registry.
- `cipher-observability`: deterministic bounded/redacted structured logging.
- `cipher`: Clap version/doctor commands and Serde doctor schema 2 output.
- Criterion benchmarks, three cargo-fuzz targets, external Cargo consumer, Rust-aware Python prerequisites, Cargo metadata dependency evidence, and Rust CI workflow.
- Active documentation, ADR-0006, planning hashes, historical labels, and documentation index migrated to Rust.

## Local verification observed

- `cargo build --workspace --locked`: passed.
- `cargo test --workspace --locked`: 39 Rust tests passed, zero failed.
- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed without warnings.
- Fuzz and external-consumer packages also passed stable rustfmt and Clippy checks with warnings denied.
- `python3 -m unittest discover -s tests -p 'test_*.py' -v`: 33 tests passed, zero failed.
- Independent decimal and Philox vector verification passed; the Rust numeric suite executes every checked-in decimal vector.
- Schema conformance passed for 9 descriptors and their frozen compatibility fixtures.
- Real `target/debug/cipher version`, human doctor, and JSON doctor passed. JSON uses `cipher-doctor/2`, reports `rustc 1.100.0`, edition 2024, and successful checks; unknown options fail. Release-mode CLI tests also pass with `debug: false`.
- `cargo run --manifest-path tests/consumer/Cargo.toml --locked`: passed with real build-info and logger calls.
- Criterion `--test` smoke passed for decimal addition, canonical encoding, Philox, scalar sum, and SHA-256.
- Locked `cargo metadata` generated deterministic dependency graph, CycloneDX 1.6 SBOM, license, and provenance artifacts under `build/evidence`.
- Documentation audit passed: authoritative hashes match, all relative Markdown links resolve, code fences are balanced, and no first-party C++/CMake/Conan source or build files remain.

## Oracle corrections found by Rust fixture execution

Directly executing the frozen vectors exposed two errors in the former Python reference generator:

1. Negative floor and ceiling were reversed. `-0.125` at scale 2 is now correctly `-0.13` for floor and `-0.12` for ceiling.
2. Parse vectors did not enforce the signed 64-bit coefficient limit. `9223372036854775808` and `-9223372036854775809` now produce overflow errors.

Regression tests were added in `tests/tooling/test_foundation_vectors.py`, and `tests/fixtures/foundation/numeric/v1/decimal.json` was regenerated from the corrected arbitrary-precision reference. Rust and C++ mathematical behavior agree with the corrected values. Schema fixture identities and compatibility-corpus digests are unchanged.

## Review corrections

- Canonical byte writing and RNG stream-key construction now reject oversized inputs instead of dropping failed writes. Configuration validates encodability at construction, and event schema encoding propagates failures.
- Logger `Secret` debug formatting is redacted, matching normal log-field behavior.
- Dependency evidence uses deterministic UUIDv5 serial numbers, CycloneDX license expressions, the `0.1.0-dev` project version, and validated non-duplicate graph identities.
- CI pins cargo-fuzz 0.13.2 and cargo-llvm-cov 0.9.4 and covers formatting/Clippy for the separate fuzz and consumer packages.
- Documentation links removed references to deleted planning records; ADR-0006 points to this current evidence.

## Open external and platform gates

- No new GitHub Actions run has been executed in this session. Ubuntu/macOS remote matrix evidence remains pending.
- Local fuzz targets compile and lint, but runtime fuzz smoke was not executed: the host uses Homebrew Rust without `rustup`, while cargo-fuzz requires nightly sanitizer support. CI installs the dated nightly and runs 100 iterations per target.
- Local coverage and sanitizer execution were not run; the CI workflow contains cargo-llvm-cov and AddressSanitizer jobs.
- Owner review remains required. IP-01/IP-02 stay `In progress` for the Rust migration until the equivalent remote evidence exists and is reviewed.

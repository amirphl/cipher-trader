# Exact foundations operator and developer runbook

## Locked build and install gate

Use one of `conan/profiles/linux-gcc14`, `linux-clang18`, or `macos-arm64`. CI requires the committed `conan.lock`; a 403 or missing lock is a dependency-supply blocker, not permission to use the system fallback for promotion evidence.

```sh
conan install . --profile:host conan/profiles/linux-clang18 --profile:build conan/profiles/linux-clang18 --lockfile conan.lock --build missing --output-folder build/conan/dev
cmake --preset dev
cmake --build --preset dev
ctest --preset dev --output-on-failure
cmake --install build/dev --prefix build/install
./build/dev/apps/cipher/cipher doctor --output json
```

The local system/FetchContent path remains diagnostic only. Install-tree consumer failures indicate an exported target/include/dependency leak; inspect `build/dev/install_consumer` and the generated `CipherTraderTargets.cmake` before changing public headers.

## Canonical vectors and compatibility corpus

```sh
python3 tools/foundation_vectors.py verify --decimal tests/fixtures/foundation/numeric/v1/decimal.json
python3 tools/foundation_vectors.py verify --rng tests/fixtures/foundation/rng/v1/philox.json
python3 tools/schema_conformance.py --schemas schemas/foundation/v1 --fixtures tests/fixtures/foundation/compatibility/v1
```

Generation is an explicit review action, never a repair step for a failed verification. Independently review arithmetic/RNG algorithm changes, schema IDs, field numbers, owners, compatibility additions, and fixture SHA-256 values. A digest mismatch after an intentional code-only refactor means canonical encoding changed; revert it or version the schema and rerun downstream parity gates. A registry ID/version or mandatory field-number reuse is rejected; add only optional fields for compatible minor evolution.

## Quality, sanitizer, fuzz, coverage, and benchmark commands

```sh
cmake --preset asan && cmake --build --preset asan && ctest --preset asan --output-on-failure
cmake --preset ubsan && cmake --build --preset ubsan && ctest --preset ubsan --output-on-failure
cmake --preset coverage && cmake --build --preset coverage && ctest --preset coverage --output-on-failure
cmake --preset fuzz && cmake --build --preset fuzz && ctest --preset fuzz --output-on-failure
cmake --preset benchmark && cmake --build --preset benchmark && ctest --preset benchmark --output-on-failure
```

TSan is Linux-only in this project. Fuzz smoke uses Clang/libFuzzer with ASan/UBSan and 100 runs per parser. On a failure, preserve the exact artifact and replay with `./build/fuzz/tests/fuzz/<target> <artifact>`. Do not add the failing input as a passing seed without a regression test. Benchmark smoke establishes reproducibility and regression baselines; IP-02 has no vector specialization to optimize.

## Time, numeric, RNG, and authentication incidents

- **Clock uncertainty or stale conversion:** quarantine the conversion sample, inspect source/target units and host/boot IDs, and retain original ticks plus uncertainty. Never overwrite raw facts or clamp negative durations.
- **Exact overflow/invalid scale:** stop the authoritative operation. Rescale explicitly with a named rounding policy; never saturate, use binary floating point, or drop residual dust.
- **RNG divergence:** compare generator/transform versions, canonical root seed/experiment/trial/label, and logical index. Worker count or cursor schedule is not part of a surviving draw identity.
- **Signature mismatch:** reject the artifact, preserve redacted diagnostic context, and verify domain, key identifier, canonical payload digest, and constant-time comparison path. HMAC authenticates shared-secret artifacts; it is not an asymmetric release signature.
- **Secret exposure:** treat logs as compromised, rotate the credential through its owner runbook, and add a redaction regression before reuse. Destruction clearing is best effort and is not a guarantee against allocator copies or core dumps.

# IP-01 Completion and IP-02 Exact Foundations Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Close the locked native build/CI gate and deliver tested exact values, clocks, random streams, security primitives, and canonical public schemas for IP-02 owner review.

**Architecture:** Locked Conan dependencies are authoritative in CI, with the existing offline fallback retained for local diagnosis. Dependency-ordered C++23 libraries expose explicit result types and canonical scalar behavior; independent Python stdlib tooling generates and verifies arbitrary-precision and cross-language vectors without becoming runtime infrastructure.

**Tech Stack:** C++23, CMake 3.25+, Ninja, Conan 2, GoogleTest, Google Benchmark, Clang libFuzzer, Python 3 stdlib, GitHub Actions.

**Spec:** `docs/superpowers/specs/2026-12-13-ip-01-ip-02-exact-foundations-design.md`; `delivery/implementation-order.md`; `architecture/schema-artifact-catalog.md`; `docs/spec/numerical-semantics.md`; `docs/spec/time-semantics.md`.

## Global Constraints

- Preserve all existing uncommitted work; do not mutate Git history/index, push, install host packages, or change external services without explicit authorization.
- C++23 is required, project warnings are errors, no exceptions cross API boundaries, and no binary floating point enters authoritative financial values.
- Use only existing/approved dependencies; Google Benchmark is optional except in the benchmark preset. Any other dependency requires an ADR.
- Every public schema/version change includes descriptors and valid/invalid compatibility fixtures in the same task.
- Canonical bytes are fixed-order and little-endian; arithmetic overflows return typed errors and never saturate.
- Engine-facing queues/buffers are fixed-capacity and report exhaustion; allocation is explicit at object construction.
- Native implementation and tests are C++; Python stdlib is limited to independent vectors, schema/tooling tests, and evidence checks.
- Tasks end with review checkpoints, not commits. Remote CI evidence and owner review are required before IP-01 is `Promoted`.

## Review Focus

- **Minimum signed coefficients and negation:** `-INT64_MIN` must overflow cleanly; Task 4 tests negation, division, rescaling, and `INT64_MIN / -1` against Python integers.
- **Counter-addressed RNG at word boundaries:** indices around `2^32`, rejected uniform integers, and cursor checkpoints must reproduce the same draws; Task 5 pins these with independent Philox vectors.
- **Malformed canonical lengths:** truncated or oversized length prefixes must fail before allocation/indexing; Tasks 2 and 7 test bounded decoding and fuzz it.
- **Timestamp range and domain misuse:** rescaling near signed limits, negative durations, stale uncertainty, and cross-domain subtraction must be explicit; Task 3 supplies boundary tests.
- **Registry/schema evolution:** reused IDs, changed mandatory field IDs, unknown optional fields, and corrupt fixtures must be rejected without invalidating supported old readers; Tasks 6–7 cover these pairs.

---

### Task 1: Locked build, quality presets, and CI evidence jobs

**Files:**
- Modify: `conanfile.py`, `CMakePresets.json`, `CMakeLists.txt`, `cmake/ProjectOptions.cmake`, `.github/workflows/ci.yml`
- Create: `conan.lock`, `conan/profiles/linux-gcc14`, `conan/profiles/linux-clang18`, `conan/profiles/macos-arm64`, `cmake/Fuzzing.cmake`, `tests/benchmarks/CMakeLists.txt`, `tests/benchmarks/foundation_benchmark.cpp`
- Create: `tools/dependency_evidence.py`, `tests/tooling/test_dependency_evidence.py`, `tests/tooling/test_ci_contract.py` updates
- Modify: `delivery/ci.md`, `delivery/dependencies.md`, `delivery/build-and-developer-experience.md`, `delivery/evidence/ip-00-ip-01.md`

**Interfaces:**
- Produces: `conan install . --profile <profile> --lockfile conan.lock --lockfile-out conan.lock --build missing`; presets `dev`, `release`, `asan`, `ubsan`, `tsan`, `coverage`, `fuzz`, and `benchmark`; CI artifacts named `native-*`, `dependency-evidence`, `sbom`, `licenses`, and `benchmark-smoke`.
- Consumes: existing targets, install consumer, and doctor/tooling tests without renaming their public commands.

- [ ] **Step 1: Extend failing tooling tests** to require locked CI installs, all presets, pinned action SHAs, graph/SBOM/license uploads, benchmark and Clang fuzz smoke, and matrix doctor/install checks.
- [ ] **Step 2: Run `python3 -m unittest tests.tooling.test_ci_contract tests.tooling.test_dependency_evidence -v`** and confirm the new assertions fail on the current workflow/missing tool.
- [ ] **Step 3: Implement dependency evidence generation** with deterministic UTF-8 JSON, CycloneDX 1.6 SBOM fields, license inventory, Conan graph input validation, and no network or package mutation.
- [ ] **Step 4: Generate `conan.lock` through Conan 2 for all three profiles**, adding only the approved `benchmark` requirement; if the remote remains unavailable, record the exact blocker and retain the verified fallback without fabricating a lockfile.
- [ ] **Step 5: Implement CMake/CI changes**, including platform checks for sanitizers/fuzzers, optional benchmark discovery, locked Conan setup, artifact uploads, and action SHAs.
- [ ] **Step 6: Run tooling tests and the available configure/build/test/install/doctor gates**, then update IP-01 evidence with actual results and leave remote/owner gates open until observed.

### Task 2: Core identities, failures, canonical values, and bounded memory

**Files:**
- Create: `libs/core/include/cipher/core/{id,error,cancellation,canonical,digest,config,bounded}.hpp`
- Create: `libs/core/src/{id,error,canonical,digest,config}.cpp`
- Modify: `libs/core/CMakeLists.txt`, `tests/unit/CMakeLists.txt`, root install/export lists
- Test: `tests/unit/core/{id,error,cancellation,canonical,config,bounded}_test.cpp`
- Create: `libs/core/fuzz/canonical_fuzz.cpp` and `tests/fixtures/foundation/core/v1/{ids,canonical}.json`

**Interfaces:**
- Produces: `template<class Tag> class StrongId`; `Error`, `ErrorCode`, `template<class T> using Result = std::expected<T, Error>`; `CancellationSource/Token`; `CanonicalWriter/Reader`; `Digest256`, `sha256(std::span<const std::byte>)`; immutable `ConfigValue/ConfigSet`; `BoundedQueue<T,N>` and `BoundedBuffer<N>`.
- All fallible parsing/arithmetic/queue operations return `Result`; `StrongId::parse(std::string_view)` accepts only canonical 36-character lowercase UUID-shaped text.

- [ ] **Step 1: Write failing tests and fixtures** for invalid/default IDs, cross-type compilation boundaries, safe error context, cancellation, SHA-256 `abc`, stable config digest/redaction, queue exhaustion, and truncated/oversized canonical input.
- [ ] **Step 2: Build `cipher_unit_tests` and confirm missing-interface failures.**
- [ ] **Step 3: Implement focused core headers/sources**, fixed-capacity storage, little-endian encoding, and SHA-256 without a new dependency.
- [ ] **Step 4: Run core tests plus ASan/UBSan where available**, then exercise the canonical fuzz target with the checked-in corpus.
- [ ] **Step 5: Review public boundaries** for exceptions, unbounded allocation, implicit ID conversion, and accidental secret output.

### Task 3: Time domains, clocks, conversion, and uncertainty

**Files:**
- Create: `libs/time/CMakeLists.txt`, `libs/time/include/cipher/time/{timestamp,clock,calendar}.hpp`, `libs/time/src/{timestamp,clock,calendar}.cpp`
- Modify: root `CMakeLists.txt`, install lists, `tests/unit/CMakeLists.txt`
- Test: `tests/unit/time/{timestamp,clock,calendar}_test.cpp`
- Create: `tests/fixtures/foundation/time/v1/timestamps.json`

**Interfaces:**
- Produces: `ExchangeEventTime`, `GatewayReceiveTime`, `NormalizedTime`, `LocalReceiveMonotonic`; `TimeUnit`, `TimeQuality`, `Uncertainty`; checked `rescale` and `convert`; `RealClock`, `SimulatedClock`, `MonotonicClock` ports; checked UTC `days_from_civil`, `civil_from_days`, and calendar policy/version records.
- Conversion returns both converted value and `ConversionRecord{offset, uncertainty, sample_age, algorithm_version}`; simulated clocks advance only by explicit `advance_to`.

- [ ] **Step 1: Write failing tests/vectors** for epoch/leap/month boundaries, scale overflow, folds/gaps policy, uncertainty addition, stale samples, negative durations, monotonic host/boot identity, wall jumps, and deterministic replay.
- [ ] **Step 2: Build and confirm failure**, then implement the standard-library-only time target depending on `cipher_core`.
- [ ] **Step 3: Run time tests on native and sanitizer builds** and verify JSON fixture expectations independently with Python `datetime`/integer arithmetic.
- [ ] **Step 4: Review that no simulated path reads host time and no API implicitly mixes timestamp domains.**

### Task 4: Exact decimals and analytical reference kernels

**Files:**
- Create: `libs/numeric/CMakeLists.txt`, `libs/numeric/include/cipher/numeric/{decimal,statistics,dsp}.hpp`, `libs/numeric/src/{decimal,statistics,dsp}.cpp`
- Modify: root build/install and unit-test registration
- Test: `tests/unit/numeric/{decimal_property,statistics,dsp}_test.cpp`
- Create: `tools/foundation_vectors.py`, `tests/tooling/test_foundation_vectors.py`, `tests/fixtures/foundation/numeric/v1/decimal.json`

**Interfaces:**
- Produces: `Decimal{int64_t coefficient, uint8_t scale}`, `RoundingMode{half_even,floor,ceiling,truncation,away_from_zero}`, checked `parse`, `to_string`, `rescale`, `add`, `subtract`, `multiply`, `divide`, `compare`, and strong `Price/Quantity/Money/Rate` wrappers.
- Produces analytical `mean`, population/sample `variance`, `rolling_sum`, and `fir_filter` with explicit insufficient/undefined/nonfinite results.
- `foundation_vectors.py verify` uses Python `decimal`/integer/Fraction references and never regenerates expected artifacts during verification.

- [ ] **Step 1: Generate reviewed failing golden cases** covering all rounding modes, signs, min/max, scale 0/18, increment conversion, monotonic rounding, division by zero, overflow, and malformed/exponent text.
- [ ] **Step 2: Write C++ property tests** comparing checked `__int128` operations with vector expectations and test analytical kernels for empty/constant/extreme/strided/nonfinite input.
- [ ] **Step 3: Build and confirm failure**, then implement exact operations with 128-bit intermediates and no authoritative float constructor.
- [ ] **Step 4: Run `python3 tools/foundation_vectors.py verify`, native numeric tests, and sanitizer tests.**
- [ ] **Step 5: Review every authoritative public signature** to ensure floating point is confined to analytical statistics/DSP.

### Task 5: Addressable RNG and scalar SIMD policy

**Files:**
- Create: `libs/rng/CMakeLists.txt`, `libs/rng/include/cipher/rng/{philox,stream,transform}.hpp`, `libs/rng/src/{philox,stream,transform}.cpp`
- Create: `libs/simd/CMakeLists.txt`, `libs/simd/include/cipher/simd/{dispatch,kernels}.hpp`, `libs/simd/src/{dispatch,kernels}.cpp`
- Modify: root build/install and unit tests
- Test: `tests/unit/rng/{philox,stream,transform}_test.cpp`, `tests/unit/simd/{dispatch,kernels}_test.cpp`
- Create: `tests/fixtures/foundation/rng/v1/philox.json`, `tests/fixtures/foundation/simd/v1/scalar.json`

**Interfaces:**
- Produces: `Philox4x32_10::draw(uint64_t counter)`, `StreamKey{root_seed,experiment,trial,label}`, `AddressableStream::at(uint64_t logical_index)`, cursor checkpoints, frozen `uniform_uint64`, `uniform_53`, and `standard_normal` version constants.
- Produces: `CpuFeatures detect_cpu_features() noexcept`, cached `DispatchPolicy`, explicit `scalar_sum`/`scalar_dot`, and dispatch forced to scalar for IP-02.

- [ ] **Step 1: Add independent Python Philox4x32-10 and transform vectors**, including standard known-answer inputs, labels, indices `0`, `1`, `2^32-1`, `2^32`, maximum counter, rejection cases, checkpoint resume, and two normal draws.
- [ ] **Step 2: Write failing C++ tests** proving scheduling/cursor independence, stream-label independence, frozen transform identity, scalar golden values, forced CPU paths, and repeated cached detection.
- [ ] **Step 3: Implement counter-based RNG and scalar dispatch** without runtime dependencies or vector kernels.
- [ ] **Step 4: Verify Python/C++ vectors and run native/sanitizer tests**, including forced scalar and native policy selection.
- [ ] **Step 5: Review canonical stream encoding and checkpoint data for stable endianness and version identities.**

### Task 6: Secrets, artifact authentication, events, and schema registry

**Files:**
- Create: `libs/security/CMakeLists.txt`, `libs/security/include/cipher/security/{secret,artifact}.hpp`, `libs/security/src/{secret,artifact}.cpp`
- Create: `libs/event/CMakeLists.txt`, `libs/event/include/cipher/event/{envelope,registry}.hpp`, `libs/event/src/{envelope,registry}.cpp`
- Modify: root build/install and unit tests
- Test: `tests/unit/security/{secret,artifact}_test.cpp`, `tests/unit/event/{envelope,registry}_test.cpp`
- Create: `tests/fixtures/foundation/security/v1/artifact.json`, `tests/fixtures/foundation/event/v1/envelopes.json`

**Interfaces:**
- Produces: redacting `SecretString`, explicit `expose_secret()`, `artifact_digest`, domain-separated `sign_artifact`/`verify_artifact` using HMAC-SHA-256 and constant-time comparison.
- Produces: `EventKind{fact,command,effect,observation}`, `EventEnvelope`, four optional IP-02 timestamps, source/ingestion sequence, correlation/causation/session IDs, bounded provenance, `Watermark`, `Heartbeat`, `SchemaDescriptor`, and fixed-capacity `SchemaRegistry`.

- [ ] **Step 1: Write failing tests/vectors** for stream/log/canonical redaction, best-effort erasure documentation, SHA/HMAC known answers, wrong-domain/tampered signatures, envelope round trips, and all four taxonomy families.
- [ ] **Step 2: Add registry tests** for unique IDs, semantic versions, owners, lifecycle, mandatory field-number reuse, compatible optional additions, unknown mandatory semantics, and capacity exhaustion.
- [ ] **Step 3: Implement security and event targets** with dependencies limited to core/time and bounded metadata.
- [ ] **Step 4: Run native/sanitizer tests and independently verify artifact/envelope vectors.**
- [ ] **Step 5: Review that HMAC is documented as symmetric authentication and no secret value appears in diagnostics or provenance.**

### Task 7: Foundational schemas, compatibility corpus, fuzzers, and operator material

**Files:**
- Create: `schemas/foundation/v1/{strong-id,exact-decimal,timestamp,error,config,event-envelope,schema-registry,rng-manifest,artifact}.schema.json`
- Create: `schemas/foundation/v1/registry.json`, `tests/fixtures/foundation/compatibility/v1/{valid,invalid}/...`
- Create: `tools/schema_conformance.py`, `tests/tooling/test_schema_conformance.py`, `tests/fuzz/{id,decimal,timestamp}_fuzz.cpp`, `tests/fuzz/CMakeLists.txt`
- Create: `delivery/runbooks/exact-foundations.md`, `delivery/evidence/ip-02.md`, `architecture/threat-models/ip-02.md`
- Modify: `architecture/schema-artifact-catalog.md`, `architecture/implementation-gap-matrix.md`, `architecture/package-manifest.md`, `delivery/implementation-order.md`

**Interfaces:**
- Produces: `python3 tools/schema_conformance.py verify` checking descriptor uniqueness, semantic versions, owners, field IDs, bounds, unknown-field/compatibility policy, fixture hashes, canonical digests, and oldest/newest reader-writer pairs.
- Produces: `cmake --preset fuzz && cmake --build --preset fuzz && ctest --preset fuzz` on supported Clang, plus benchmark and runbook commands.

- [ ] **Step 1: Write failing schema-conformance tests** for duplicate IDs/field numbers, reused retired IDs, missing owner/version/fixture, unknown mandatory fields, corrupt length/depth/digest, and invalid compatibility pairs.
- [ ] **Step 2: Implement descriptors, valid/invalid corpus, and deterministic conformance tool** with size/depth bounds and no third-party JSON package.
- [ ] **Step 3: Add parser/decoder fuzz targets and smoke regression corpus**, linking the same public parsers used by native tests.
- [ ] **Step 4: Add benchmark smoke cases** for decimal add/divide, canonical encoding, RNG indexed draws, scalar DSP, and SHA-256; record baseline results without treating them as optimization targets.
- [ ] **Step 5: Document threat/failure behavior and runbooks**, including digest mismatch, overflow, uncertainty, fuzz reproduction, RNG/schema version changes, locked builds, coverage, sanitizers, and benchmark execution.
- [ ] **Step 6: Run schema, fuzz-smoke, benchmark-smoke, and documentation contract tests**, then update progress states from actual evidence only.

### Task 8: End-to-end gate verification and owner handoff

**Files:**
- Modify: `delivery/evidence/ip-00-ip-01.md`, `delivery/evidence/ip-02.md`, `delivery/implementation-order.md`, `architecture/production-readiness.md`

**Interfaces:**
- Produces: reproducible command/result ledger, compiler/dependency identities, artifact hashes, remote run URLs when supplied/observed, open external gates, and explicit IP-01/IP-02 status transitions.

- [ ] **Step 1: Run `python3 -m unittest discover -s tests -p 'test_*.py' -v` and `python3 tools/schema_conformance.py verify`.**
- [ ] **Step 2: Configure a fresh locked build, compile all default targets, run CTest/install consumer, and execute real `cipher doctor --output json`.**
- [ ] **Step 3: Run formatting, clang-tidy, ASan, UBSan, fuzz smoke, coverage, forced dispatch, and benchmark smoke where supported; record any unavailable tool exactly.**
- [ ] **Step 4: Run `git diff --check` and inspect all new files**, removing only generated artifacts created by this implementation that are not deliverables.
- [ ] **Step 5: Update evidence states:** IP-01 becomes `Gate evidence ready` only when local and remote matrix gates pass; `Promoted` only after owner review. IP-02 becomes `Gate evidence ready` only after all local/cross-path vectors and available CI checks pass.
- [ ] **Step 6: Hand off exact remaining external actions** (remote run and owner review) with no promotion claim based solely on local source/tests.

## Self-review record

- **Spec coverage:** Tasks 1 and 8 close IP-01; Tasks 2–7 implement every IP-02 package, foundational schemas, compatibility/fuzz/benchmark/security/operator deliverables, and gate evidence.
- **Step scan:** each task has failing tests, implementation, executable verification, and a review gate; external lockfile/CI limitations are recorded rather than bypassed.
- **Type consistency:** core `Result`/`Error`, canonical encoding, time domains, decimal operations, RNG versions, and schema identities flow in one dependency direction into event/security consumers.
- **Review focus:** signed minima, RNG boundaries/rejection, malformed lengths, time-domain/range misuse, and schema evolution each have owning tests.
- **Proportion:** the plan fixes interfaces, files, vectors, and gates while leaving ordinary implementation bodies to the executor.

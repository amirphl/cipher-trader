# Executable Oracle and Native Foundation Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Complete implementation units IP-00 and IP-01 by producing a reproducible external reference `TestOnClosePosition` oracle fixture and a clean, tested native CMake/Conan/CLI foundation.

**Architecture:** A Python extraction tool runs the pinned external reference engine against persisted candle inputs and writes canonical, reviewable JSON artifacts. The native project is a target-based CMake/Conan build with a minimal `cipher doctor` executable, explicit core/observability libraries, and CI running tests and installation checks. Reference oracle setup and native builds are independent so a missing Python dependency never corrupts the host environment or blocks native compilation.

**Tech Stack:** Python 3.10+ compatible with pinned reference framework 3.1.1; C++23; CMake; Ninja; Conan 2; CLI11; spdlog/fmt; GoogleTest; Python stdlib `unittest` for fixture-tool tests.

**Spec:** `delivery/first-vertical-slice.md` work packages 0 and 1; `delivery/implementation-order.md` IP-00/IP-01; `architecture/baseline.md`; `architecture/schema-artifact-catalog.md`; `docs/spec/numerical-semantics.md`; `docs/spec/time-semantics.md`.

## Global Constraints

- Reference oracle revision is exactly `44a0ed432fd74133edaf273f3b56100042f564b3`; stop if the checked-out revision differs or its source is dirty.
- The reference strategy is `TestOnClosePosition`: Sandbox futures, BTC-USDT, 1m, cross leverage 1, fee 0, starting balance 10,000, one long unit entered at 10 and exited at 12.
- Preserve generated candle inputs between oracle runs; random volume is generated once and then frozen. Verification never silently regenerates inputs or expected outputs.
- Exact decimal fixture values are canonical decimal strings, not binary-float serializations. Timestamps are integer milliseconds in the legacy fixture with explicit `milliseconds` / `exchange_event` metadata.
- Do not modify the external reference checkout. Do not restart reference-framework services. Do not install Python packages without explicit user approval; report a compatible interpreter command when available.
- C++23 is required with extensions disabled. Project warnings are errors; third-party warnings are not promoted.
- All production and native implementation is C++23. Python is limited to the minimal external-oracle extraction tool and its stdlib tooling tests; shell/YAML are limited to bootstrap and CI glue. No additional implementation languages are introduced.
- No trading-domain implementation, venue network access, live execution, or accelerated engine is in this batch.
- Do not commit, push, reset, rebase, or otherwise mutate Git history/index unless the user explicitly asks. Each task ends with a review checkpoint instead of a commit step.
- Keep existing unrelated working-tree changes intact and stage nothing automatically.
- The restricted legacy product identifier identified by the user is forbidden in Cipher Trader source files, source packages and native interfaces, while Markdown may name the external reference framework and checkout. Use `cipher` for the executable/C++ namespace and `cipher_trader` for compound identifiers.
- Reference tooling obtains its external module name from `CIPHER_REFERENCE_PYTHON_MODULE`; no external product literal or checkout path is persisted in project artifacts.

## Review Focus

- **Randomized legacy candle volumes:** verification must reuse the persisted `candles.json`; Task 2 tests this by changing only the verified expected artifact and proving a mismatch without changing candles.
- **Wrong or dirty reference source:** extraction must stop before running the engine; Task 1 tests a wrong commit and a dirty sentinel file.
- **Missing/incompatible Python packages:** tooling must produce one actionable diagnostic and must not invoke package installation; Task 1 tests the missing-module path with an isolated `PYTHONPATH`.
- **Compiler/library feature drift:** CMake must fail clearly when C++23 or required dependencies are unavailable; Task 3 configures the real compiler and Task 7 exercises the supported CI matrix.
- **CLI automation contracts:** human diagnostics and machine output must remain separate; Task 5 tests valid JSON, unknown options, exit codes, and an empty stderr stream on successful `--output json`.

---

### Task 1: Oracle environment probe and canonical manifest

**Files:**
- Create: `tools/cipher_oracle.py`
- Create: `tools/__init__.py`
- Test: `tests/tooling/test_cipher_oracle.py`
- Create: `tests/fixtures/legacy/test_on_close_position/v1/manifest.template.json`

**Interfaces:**
- Consumes: External reference repository path supplied as `--reference-root`; pinned revision from Global Constraints.
- Produces: `python3 tools/cipher_oracle.py probe --reference-root <path>` returning zero only for the exact clean commit and an importable configured reference environment; `probe_report(...) -> dict` with `reference_commit`, `python_version`, `platform`, and sorted `dependency_versions`.

- [ ] **Step 1: Write failing tool tests**

Use `unittest` with temporary fake repositories and mocked subprocess/import results. Cover: correct clean commit succeeds; wrong commit fails; dirty sentinel fails before engine execution; missing reference dependency reports the module and contains no `pip`, `uv pip`, or `conda install` invocation; probe JSON has sorted keys and no absolute host paths in persisted output.

- [ ] **Step 2: Run tests to verify they fail**

Run: `python3 -m unittest tests.tooling.test_cipher_oracle -v`
Expected: FAIL because `tools.cipher_oracle` does not exist.

- [ ] **Step 3: Implement the probe and manifest support**

Implement explicit `probe`, `generate`, and `verify` subcommands. `probe` uses `git rev-parse HEAD` and `git status --porcelain --untracked-files=no`, then imports the module named by `CIPHER_REFERENCE_PYTHON_MODULE` and records package versions. Reuse one `canonical_json` writer with UTF-8, sorted keys, two-space indentation, and a trailing newline. `manifest.template.json` names the strategy, fixture schema `cipher-legacy-fixture/1`, input/output filenames, exact commit, license `MIT`, and required timestamp/decimal conventions.

- [ ] **Step 4: Run tool tests and the real probe**

Run: `python3 -m unittest tests.tooling.test_cipher_oracle -v`
Expected: PASS.

Run: `python3 tools/cipher_oracle.py probe --reference-root /path/to/reference`
Expected: exact commit is reported. If imports fail, record the actionable environment blocker and continue native tasks; do not install packages.

- [ ] **Step 5: Review checkpoint**

Review only `tools/cipher_oracle.py`, its tests, and the manifest template. Confirm no external reference file or host Python environment changed.

### Task 2: Deterministic candle capture and oracle extraction

**Files:**
- Modify: `tools/cipher_oracle.py`
- Test: `tests/tooling/test_cipher_oracle.py`
- Create: `tests/fixtures/legacy/test_on_close_position/v1/candles.json`
- Create: `tests/fixtures/legacy/test_on_close_position/v1/config.json`
- Create: `tests/fixtures/legacy/test_on_close_position/v1/expected.json`
- Create: `tests/fixtures/legacy/test_on_close_position/v1/manifest.json`

**Interfaces:**
- Consumes: `<reference-module>.factories.candles_from_close_prices`, `<reference-module>.modes.backtest_mode.run`, `<reference-module>.store.store` resolved from `CIPHER_REFERENCE_PYTHON_MODULE`, and the exact strategy/configuration from Global Constraints.
- Produces: `generate --reference-root <path> --output tests/fixtures/legacy/test_on_close_position/v1` and idempotent `verify` over the same files; normalized trade/order records exclude random UUID/session fields.

- [ ] **Step 1: Add failing deterministic-extraction tests**

Test that two verification runs over frozen candles produce byte-identical normalized output. Assert one closed long trade, entry price `"10"`, exit price `"12"`, quantity `"1"`, fee `"0"`, PNL `"2"`, final wallet balance `"10002"`, and no open position. Test that `verify` refuses absent/corrupt fixtures and never updates them automatically.

- [ ] **Step 2: Run tests to verify they fail**

Run: `python3 -m unittest tests.tooling.test_cipher_oracle -v`
Expected: FAIL on unimplemented `generate`/`verify` behavior.

- [ ] **Step 3: Implement generation and verification**

Generate 99 one-minute candles from close prices `range(1, 100)` once, persist all six legacy columns, and reuse them for subsequent runs. Call the same backtest path as `single_route_backtest('TestOnClosePosition')`. Serialize candles as integer timestamp plus decimal strings; normalize closed-trade `to_dict_with_orders`, order status/timestamps/prices/quantities, final exchange balance and position state. Write SHA-256 hashes and probe identity into `manifest.json`.

- [ ] **Step 4: Run the oracle twice and prove stability**

Run: `python3 -m unittest tests.tooling.test_cipher_oracle -v`
Expected: PASS.

Run: `python3 tools/cipher_oracle.py generate --reference-root /path/to/reference --output tests/fixtures/legacy/test_on_close_position/v1`
Then: `python3 tools/cipher_oracle.py verify --reference-root /path/to/reference --output tests/fixtures/legacy/test_on_close_position/v1`
Expected: generation succeeds once in an approved compatible environment; verification reports identical fixture hashes. If the environment is blocked, leave generated artifacts absent and mark IP-00 blocked while continuing IP-01.

- [ ] **Step 5: Review the actual fixture diff**

Review entry/exit order sequence and accounting against the strategy. Never regenerate expected output merely to make a mismatch disappear.

### Task 3: Native CMake/Conan targets and quality presets

**Files:**
- Create: `CMakeLists.txt`
- Create: `CMakePresets.json`
- Create: `conanfile.py`
- Create: `conan.lock`
- Create: `cmake/ProjectOptions.cmake`
- Create: `cmake/CompilerWarnings.cmake`
- Create: `libs/core/CMakeLists.txt`
- Create: `libs/observability/CMakeLists.txt`
- Create: `apps/cipher/CMakeLists.txt`
- Create: `tests/unit/CMakeLists.txt`
- Create: `tests/cmake/consumer_test.cmake`
- Create: `.clang-format`
- Create: `.clang-tidy`
- Create: `.editorconfig`
- Create: `.gitignore`

**Interfaces:**
- Consumes: CMake, Ninja, Conan 2 and supported host compiler.
- Produces: targets `cipher_core`, `cipher_observability`, `cipher_cli`, `cipher_unit_tests`; presets `dev`, `release`, `asan`, `ubsan`, `tsan`, `coverage`, and `benchmark` with explicit unsupported-platform diagnostics where needed.

- [ ] **Step 1: Add a failing CMake consumer/configure test**

Create a CTest script that configures and builds `cipher_cli` and runs its unit-test target. Before implementation, assert the expected targets and CTest registration are absent.

- [ ] **Step 2: Run configure to verify the missing foundation fails**

Run: `conan install . --output-folder=build/conan/dev --build=missing --settings build_type=Debug --generator CMakeDeps --generator CMakeToolchain`
Then: `cmake --preset dev`
Expected: FAIL because the Conan project/CMake configuration is incomplete.

- [ ] **Step 3: Implement target-based build configuration**

Use C++23, no extensions, hidden visibility, explicit public/private dependencies, `compile_commands.json`, and no global include/link directories. Set the `cipher_cli` runtime output to `build/dev/apps/cipher/cipher` for the dev preset. Pin CLI11, spdlog/fmt and GoogleTest in `conanfile.py`; generate and commit-ready `conan.lock` through Conan without hand-editing generated content. Put warning/sanitizer logic in named CMake modules and keep generated build output ignored.

- [ ] **Step 4: Configure and build the real native targets**

Run: `conan install . --output-folder=build/conan/dev --build=missing --settings build_type=Debug --generator CMakeDeps --generator CMakeToolchain --lockfile-out=conan.lock`
Then: `cmake --preset dev && cmake --build --preset dev`
Expected: targets compile after Tasks 4–5 provide their sources; before then, only documented missing-source failures remain.

- [ ] **Step 5: Review dependency and build-output hygiene**

Confirm only intentional source/config files are outside ignored build directories and third-party warnings are not treated as project warnings.

### Task 4: Build identity and minimal structured observability

**Files:**
- Create: `libs/core/include/cipher/core/build_info.hpp`
- Create: `libs/core/src/build_info.cpp`
- Create: `libs/observability/include/cipher/observability/logger.hpp`
- Create: `libs/observability/src/logger.cpp`
- Test: `tests/unit/core/build_info_test.cpp`
- Test: `tests/unit/observability/logger_test.cpp`

**Interfaces:**
- Produces: `cipher::core::BuildInfo cipher::core::build_info() noexcept` with product version `0.1.0-dev`, C++ standard, compiler and debug/release fields; `cipher::observability::Logger::log(Level, std::string_view event, Fields)` writes bounded structured records without secrets.

- [ ] **Step 1: Write failing build-info and logger tests**

Assert product/version/compiler fields are nonempty, `cxx_standard == 202302L` where the standard library supplies it, and debug state matches the build. Logger tests verify stable event names, valid escaped JSON, bounded field lengths, and redaction of fields marked secret.

- [ ] **Step 2: Build tests to verify they fail**

Run: `cmake --build --preset dev --target cipher_unit_tests`
Expected: FAIL because public headers/sources are missing.

- [ ] **Step 3: Implement build identity and logger**

Generate compiler/build definitions privately through CMake; keep the returned `BuildInfo` value-owned. Use spdlog/fmt behind the logger implementation and expose neither dependency in public headers. Redact by typed field classification rather than key-name guessing.

- [ ] **Step 4: Run unit tests**

Run: `ctest --preset dev --output-on-failure`
Expected: build-info and logger tests PASS.

- [ ] **Step 5: Review public dependency leakage**

Confirm consumers include only Cipher Trader headers and do not inherit spdlog/fmt types or include paths publicly.

### Task 5: `cipher doctor` and versioned machine output

**Files:**
- Create: `apps/cipher/main.cpp`
- Create: `apps/cipher/doctor.hpp`
- Create: `apps/cipher/doctor.cpp`
- Test: `tests/integration/doctor_test.py`
- Modify: `tests/unit/CMakeLists.txt`

**Interfaces:**
- Consumes: `cipher::core::build_info()` and the observability port from Task 4.
- Produces: `cipher version`, `cipher doctor`, and `cipher doctor --output json`; doctor schema `cipher-doctor/1` with `status`, `product`, `version`, `build`, and `checks` fields.

- [ ] **Step 1: Write failing CLI integration tests**

Run the built executable from Python stdlib tests. Assert `version` exits 0; `doctor --output json` exits 0, emits exactly one valid JSON object on stdout and nothing on stderr; unknown options return nonzero; help includes both commands; machine output contains schema/version/build/checks and no absolute source path.

- [ ] **Step 2: Run CLI tests to verify they fail**

Run: `python3 -m unittest tests.integration.doctor_test -v`
Expected: FAIL because the executable/CLI behavior is missing.

- [ ] **Step 3: Implement the CLI11 composition root**

Keep command validation and DTO assembly in `doctor.cpp`; `main.cpp` only constructs services and maps typed failures to exit codes. `--output json` is stable and versioned; human progress/diagnostics go to stderr.

- [ ] **Step 4: Run CLI and native tests**

Run: `python3 -m unittest tests.integration.doctor_test -v && ctest --preset dev --output-on-failure`
Expected: PASS.

- [ ] **Step 5: Exercise real user calls**

Run: `./build/dev/apps/cipher/cipher doctor --output json`
Expected: valid `cipher-doctor/1` output with `status: "ok"` and successful native checks.

### Task 6: Non-mutating bootstrap and prerequisite diagnostics

**Files:**
- Create: `tools/bootstrap.sh`
- Create: `tools/check_prerequisites.py`
- Test: `tests/tooling/test_check_prerequisites.py`
- Modify: `README.md`

**Interfaces:**
- Produces: `./tools/bootstrap.sh` with read-only checks and OS-specific install guidance for Arch, Ubuntu and macOS; `--check-only` is the default behavior.

- [ ] **Step 1: Write failing prerequisite tests**

Mock tool/version probes for complete, missing-Ninja, old-CMake, missing-Conan and unsupported-compiler cases. Assert actionable guidance, stable exit codes and no package-manager execution.

- [ ] **Step 2: Run prerequisite tests to verify they fail**

Run: `python3 -m unittest tests.tooling.test_check_prerequisites -v`
Expected: FAIL because the checker is missing.

- [ ] **Step 3: Implement diagnostics and document exact commands**

Check CMake, Ninja, Conan, compiler and Python needed by Conan. Print guidance without `sudo`, installation or OS mutation. Document Conan/CMake/build/test commands and the separate Cipher Trader oracle environment requirement.

- [ ] **Step 4: Run the real bootstrap and tests**

Run: `python3 -m unittest tests.tooling.test_check_prerequisites -v && ./tools/bootstrap.sh`
Expected: tests PASS; bootstrap reports actual host capabilities without installing anything.

- [ ] **Step 5: Review documentation against actual behavior**

Run every documented read-only/native command from a clean build directory and fix stale command names or paths.

### Task 7: CI, release hygiene and IP-00/IP-01 gate verification

**Files:**
- Create: `.github/workflows/ci.yml`
- Create: `tests/tooling/test_ci_contract.py`
- Create: `delivery/evidence/ip-00-ip-01.md`
- Modify: `delivery/implementation-order.md`
- Modify: `architecture/production-readiness.md`

**Interfaces:**
- Consumes: all prior task commands and artifacts.
- Produces: CI jobs for format, configure/build, unit/integration/tool tests, dependency graph, install-tree consumer, package/license/SBOM smoke, and optional native sanitizer jobs; evidence records actual results and any blocked oracle environment.

- [ ] **Step 1: Add failing workflow/artifact checks**

Test that every documented local gate appears in CI, build directories are not tracked, the Cipher Trader revision is pinned in the oracle job, and evidence cannot claim an unrun oracle passed.

- [ ] **Step 2: Run checks to verify they fail**

Run: `python3 -m unittest tests.tooling.test_ci_contract -v`
Expected: FAIL before workflow/evidence files exist.

- [ ] **Step 3: Implement CI and evidence ledger**

Use clean checkouts and locked Conan dependencies. Run the oracle only with a compatible pinned Python environment and never bypass its revision/dirty-tree checks. Record numeric native configure/build/test baselines and mark IP-00/IP-01 as `Gate evidence ready` only after their actual gates pass.

- [ ] **Step 4: Run complete local verification**

Run:
`python3 -m unittest discover -s tests -p 'test_*.py' -v`
`cmake --build --preset dev`
`ctest --preset dev --output-on-failure`
`./tools/bootstrap.sh`
`./build/dev/apps/cipher/cipher doctor --output json`
Expected: all available native/tool gates PASS; the Cipher Trader fixture is either verified twice byte-for-byte or explicitly recorded as blocked with no fake artifacts.

- [ ] **Step 5: Final scope and working-tree review**

Run `git diff --check`, inspect `git status --short --untracked-files=all`, remove only generated files created by this batch that are intentionally unneeded, and verify no external reference source, host service, Git history/index or unrelated user file changed. Request owner review before marking either implementation unit `Promoted`.

## Self-review record

- **Spec coverage:** IP-00 maps to Tasks 1–2; IP-01 maps to Tasks 1 and 3–7. Later IP-02 exact-value/schema implementation is intentionally outside this plan.
- **Type consistency:** `BuildInfo`, `Logger`, CLI DTO and fixture command names are defined once and consumed with those names.
- **Failure coverage:** each Review Focus item has a real negative test and an owning task.
- **Proportion:** the plan specifies boundaries and observable results; implementation bodies remain with the executor.
- **Blocked behavior:** an unavailable Cipher Trader Python environment blocks only IP-00 artifact completion and is never hidden by generated fake output or automatic package installation.

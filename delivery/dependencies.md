# Dependency management plan

## Policy

Conan 2 lockfiles and profiles pin native dependencies. Every dependency has owner, purpose, version/range, source, checksum, license, transitive inventory, CVE policy, platform availability, update cadence, and hot-path classification. System dependencies are limited to compiler, CMake, Ninja, Conan, and OS SDK where practical.

## Approved role mapping

Use C++23/`std::ranges` internally where Python used pydash/fnc/dotenv/aiofiles/timeloop-style conveniences. Use `std::chrono` plus `date/tz`; CLI11; xtensor; Eigen; Boost.Math; Arrow C++/Parquet; DuckDB C API; libpqxx; Boost.Asio/Beast; OpenSSL; simdjson and low-volume nlohmann/json; Drogon; redis-plus-plus/hiredis only outside trading state; jwt-cpp; libsodium; libsecp256k1; Trust Wallet Core after DEX security review; msgpack-c; tabulate; GoogleTest/Mock; Google Benchmark; Taskflow; ONNX Runtime; optional MLpack/Matplot++; pybind11; QuickFIX; QuantLib; prometheus-cpp; OpenTelemetry; zstd; and Clang libFuzzer.

Eliminate blinker, wsaccel, statsmodels, joblib in native runtime, starkbank-ecdsa duplication, jesse-rust after parity, Uvicorn, Ray, and ORM coupling. Retain Optuna, official MCP SDK, and arbitrary sklearn training only in isolated temporary Python sidecars. Python is never embedded in `traderd`.

## Addendum candidates requiring evaluation

`extra.md` introduces candidates, not automatic approvals: Random123/Philox for cross-platform addressable RNG, Google Highway for selectively measured SIMD kernels, Tracy for compile-time optional profiling, oneTBB for bounded task arenas/NUMA-aware research scheduling, mimalloc or jemalloc for profile-specific allocator experiments, and Aeron/Aeron Archive for future separated low-latency processes. `architecture/low-latency-live.md` additionally requires measured review for PGO/post-link tools, huge pages and kernel-bypass/user-space networking. Distributed object storage and frontend frameworks are selected only by their owning ADRs. Portfolio construction, scenario risk, model governance and TCA initially reuse approved Eigen/Boost.Math/native components; no new universal dependency is mandated. Each candidate must pass the same license, security, platform, lockfile, footprint and benchmark review. Scalar/native, system-allocator, in-process and Unix-socket paths remain functional; none of these candidates becomes a universal dependency merely because an extension seam exists.

## Current foundation inventory

The initial lockfile covers CLI11 2.6.2, fmt 12.1.0, spdlog 1.17.0, GoogleTest 1.17.0, and Google Benchmark 1.9.4. Profiles live under `conan/profiles` for Linux GCC 14, Linux Clang 18, and macOS ARM64 Apple Clang. CI requires `--lockfile conan.lock`; local CMake fallback is diagnostic only and is not release provenance. The 2026-12-14 Conan Center HTTP 403 prevented lock generation and is recorded in the IP-01 evidence.

## Review

No convenience package is added merely to imitate a Python API. Prefer small Jesse abstractions where the need is narrow. Updates run unit/integration/parity/fuzz/license and performance gates, with special scrutiny for timezone, NumPy-reference, crypto, network, storage-format, and ABI behavior.

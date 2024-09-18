# Rust dependency integration guide

The goal is to preserve required behavior with a small, reviewable Rust dependency graph, not to reproduce Jesse's Python dependency graph one for one. Every crate or native library needs an owner, purpose, locked version, source, license, transitive inventory, security policy, platform support, and hot-path classification.

Four outcomes apply: **Rust crate** for a selected ecosystem library, **Internal** for standard-library or project-owned code, **Hybrid** for a process-isolated compatibility service, and **Remove** for functionality that has no target consumer.

## Dependency mapping

| Python dependency | Rust target | Decision | Guidance |
| --- | --- | --- | --- |
| `arrow` date/time | `chrono` and `chrono-tz` only where standard time types are insufficient | Rust crate | Keep timestamp domains in project-owned types. Record timezone database and local fold/gap policy explicitly. |
| `blinker` | typed event engine | Remove | Do not introduce a second general callback bus. |
| `click` | `clap` | Rust crate | Used by `cipher`; derive-based commands and validated value enums. |
| `numpy` | `ndarray`, `nalgebra`, and project-owned slices/SoA containers | Rust crate | Numerical containers stay out of domain identity and accounting types. |
| `pandas` | `arrow-rs`, `parquet`, `duckdb`, typed records | Rust crate | Use Arrow/Parquet for datasets and DuckDB for analytical queries behind storage ports. |
| `peewee` | `sqlx` repositories | Rust crate | Keep persistence records separate from domain objects; no active-record coupling. |
| `psycopg2-binary` | `sqlx` with PostgreSQL | Rust crate | Typed queries and checked migrations belong to storage adapters. |
| `pydash` | Rust iterators and standard collections | Internal | No convenience port. |
| `fnc` | Rust iterators | Internal | No convenience port. |
| `pytest` | Rust built-in tests plus `proptest` where generated properties are needed | Rust crate | Test doubles implement explicit traits; no mocking framework is mandatory. |
| `requests` | `reqwest` over Tokio and rustls | Rust crate | Share transport policy with venue adapters. |
| `scipy` | `ndarray`, `nalgebra`, `statrs`, and project numerical kernels | Rust crate | Port only used operations and prove them with independent vectors. |
| `statsmodels` | project OLS over `nalgebra` QR/SVD | Internal | No large statistics framework for simple regression. |
| `tabulate` | `comfy-table` | Rust crate | Presentation only. |
| `timeloop` | Tokio timers | Rust crate | Use the same runtime cancellation/deadline policy as networking. |
| `websocket-client` | `tokio-tungstenite` | Rust crate | Share Tokio transport and backpressure policy. |
| `wsaccel` | native Rust WebSocket implementation | Remove | No accelerator package. |
| `simplejson` | `serde`/`serde_json`; `simd-json` only after measured need and safety review | Rust crate | Canonical trading encoding remains project-owned and schema-versioned. |
| `aioredis` | `redis` crate with its supported async mode | Rust crate | Redis remains outside authoritative trading state. |
| `redis` | same `redis` crate | Rust crate | Do not maintain duplicate clients. |
| `fastapi` | `axum` | Rust crate | Control-plane REST/WebSocket server. |
| `uvicorn` | Axum/Tokio runtime | Remove | The Rust server owns its runtime directly. |
| `websockets` | Axum server and `tokio-tungstenite` client | Rust crate | Separate inbound and outbound roles. |
| `python-dotenv` | `std::env` and project configuration loader | Internal | TOML is primary; environment variables are deployment overrides. |
| `aiofiles` | `tokio::fs` or bounded blocking I/O tasks | Rust crate | Blocking filesystem work stays off the trading hot path. |
| `PyJWT` | `jsonwebtoken` | Rust crate | Validate algorithm, issuer, audience, expiry, and key policy explicitly. |
| `cryptography` | RustCrypto crates, `ring`, and rustls | Rust crate | Use reviewed implementations; do not invent cryptographic primitives. |
| `ecdsa` | `k256` or `secp256k1` according to curve/signature semantics | Rust crate | Curve-specific signing stays behind the signer port. |
| `optuna` | process-isolated Optuna sidecar initially | Hybrid | A native Rust study/sampler/pruner replacement requires separate parity evidence. |
| `ray` | Tokio process coordinator plus Rayon for measured in-process work | Rust crate | Independent trials remain process-isolated by default. |
| `eth-account` | reviewed `alloy`/`k256` signer components | Rust crate | Policy validation precedes signing; keys never enter venue adapters. |
| `msgpack` | `rmp-serde` | Rust crate | Version schemas and bound input sizes. |
| `starkbank-ecdsa` | one selected Rust curve stack | Remove | Avoid duplicate ECDSA implementations. |
| `jesse-rust` | reviewed Rust kernels in `numeric`/`indicators` | Internal | Reuse algorithmic behavior through golden vectors rather than wrapping Python. |
| `mcp` | temporary process-isolated official Python SDK sidecar | Hybrid | A Rust MCP SDK may replace it after conformance and maintenance review. |
| `joblib` | ONNX, MessagePack, or Parquet artifact formats | Remove | Python pickle/joblib never enters the native model boundary. |
| `scikit-learn` | isolated Python trainer; `ort` for ONNX inference; `linfa` for reviewed native training | Hybrid | Arbitrary sklearn compatibility remains outside `traderd`. |
| `matplotlib` | `plotters` or frontend rendering | Rust crate | Native reports use structured chart data; interactive charts belong to the frontend. |

## Current foundation inventory

The initial workspace uses:

| Role | Selected crate |
| --- | --- |
| CLI | `clap` |
| JSON | `serde` and `serde_json` |
| SHA-256 | `sha2` |
| HMAC-SHA-256 | `hmac` |
| Constant-time comparison | `subtle` |
| Secret zeroization | `zeroize` |
| Benchmarks | `criterion` |
| Fuzzing | `libfuzzer-sys` through cargo-fuzz |

Exact versions and transitive identities are committed in `Cargo.lock`. Foundation domain types use the Rust standard library and project code. Existing scalar SIMD and Philox implementations require no external runtime crate.

## Numerical boundary

Do not recreate a Python scientific environment. Keep exact financial values in the project `Decimal` type with signed 64-bit coefficients, scales through 18, and checked `i128` intermediates. Use `f64` only for analytical kernels with documented nonfinite behavior and tolerances.

Prefer slices and explicit struct-of-arrays layouts in hot paths. `ndarray` belongs to multidimensional numerical operations, `nalgebra` to linear algebra, and `statrs` to reviewed distributions/special functions. Each implementation needs independent reference vectors and batch/stream parity tests.

## Native libraries and FFI

Rust is the production implementation language. A third-party C or C++ library is permissible only when no reviewed Rust equivalent satisfies the contract and an ADR approves the boundary. Examples include DuckDB, ONNX Runtime, QuickFIX, QuantLib, or Aeron. Wrap handles and ownership in Rust types, keep native types out of domain APIs, pin upstream artifacts, and run sanitizer/ABI tests. The public plugin ABI remains C and never exposes a Rust compiler ABI.

## Sidecars and Python interoperability

Optuna, arbitrary sklearn training, and the official MCP SDK remain isolated temporary Python services. PyO3 is the candidate for the planned public Python SDK. Python is never embedded in `traderd`, and no sidecar may bypass authenticated application commands.

## Addendum candidates

Portable SIMD, allocator selection, profiling, distributed transport, object storage, GPU execution, and frontend frameworks are extension-specific decisions. Candidates such as `wide`, `mimalloc`, `jemallocator`, `tracing`, `tracy-client`, Rayon, Aeron clients, and object-store crates require the same license/security/platform/determinism/benchmark review. Scalar, system-allocator, in-process, and Unix-socket paths remain functional unless an ADR says otherwise.

## Review rule

No crate is added merely to imitate a Python API. Prefer a small project-owned abstraction for narrow behavior. Updates run unit/integration/parity/fuzz/license/performance gates, with additional scrutiny for timezones, numerical references, cryptography, networking, storage formats, and FFI ownership.

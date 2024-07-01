# C++23 Library Integration Report for Jesse Rewrite

The goal should **not** be to reproduce the Python dependency graph one-for-one. Several Python packages exist because Python lacks facilities that C++23 or your new architecture already provides. In those cases, the correct replacement is often **no external dependency**.

I would classify dependencies into four outcomes: **Native** means use a C/C++ library; **Stdlib/Internal** means replace it with C++23 or a small Jesse abstraction; **Hybrid** means keep Python temporarily behind a process/binding boundary; **Remove** means the dependency should disappear.

One important naming trap: Jesse's Python `arrow` package is the Python date/time library, not Apache Arrow. The Python package provides date/time parsing, timezone conversion, shifting, etc. ([arrow.readthedocs.io][1])

## 1. Recommended dependency mapping

| Python dependency  | C++23 replacement                                          |            Decision | Recommendation for Jesse                                                                                                                                                                                                                                                                                                  |
| ------------------ | ---------------------------------------------------------- | ------------------: | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `arrow`            | `std::chrono` + Howard Hinnant `date/tz`                   |          **Native** | Use `std::chrono` as Jesse's public abstraction. Use `date/tz` underneath where stdlib timezone support differs between GCC/libstdc++, Clang/libc++, and Apple Clang. The `date` library includes IANA timezone support and much of it became the basis of C++20 chrono calendar/timezone facilities. ([GitHub][2])       |
| `blinker`          | `Boost.Signals2` or Jesse event bus                        | **Remove / Native** | Do not introduce Signals2 unless actual synchronous signal/slot semantics are needed. Jesse's main runtime should use the typed event engine. If a Blinker-style callback system is needed for UI/control-plane code, Signals2 is a mature thread-safe signal/slot implementation. ([Boost][3])                           |
| `click`            | `CLI11`                                                    |          **Native** | Excellent fit. Subcommands, validation, flags, config-friendly API, lightweight and cross-platform. CLI11 is explicitly influenced by Python CLI libraries including Click-like ergonomics. ([cliutils.github.io][4])                                                                                                     |
| `numpy`            | `xtensor` + Eigen + native SoA containers                  |          **Native** | `xtensor` is the closest NumPy semantic replacement: multidimensional arrays, broadcasting, views, lazy expressions. Use Eigen for linear algebra. For the trading hot path prefer Jesse-owned `std::vector`/`std::span`/SoA containers rather than making xtensor your domain data model. ([GitHub][5])                  |
| `pandas`           | Apache Arrow C++ + DuckDB + native structs                 |          **Native** | Don't seek a full pandas clone. Use native structures inside the engine, Arrow tables/Parquet for analytical datasets, and DuckDB for filtering/grouping/report queries. Apache Arrow has a first-class C++ implementation covering tabular data, compute and file formats. ([Apache Arrow][6])                           |
| `peewee`           | `libpqxx` + Repository pattern                             |          **Native** | I recommend **not using a C++ ORM**. Separate domain objects from persistence and write typed repositories over libpqxx. If an ORM is absolutely desired, ODB is the closest serious alternative, but I would not make it architectural infrastructure.                                                                   |
| `psycopg2-binary`  | `libpqxx`                                                  |          **Native** | Clear choice for PostgreSQL. PostgreSQL itself lists libpqxx as its C++ client API. ([PostgreSQL][7])                                                                                                                                                                                                                     |
| `pydash`           | `std::ranges`, `<algorithm>`, containers                   |          **Stdlib** | Remove. Most lodash/pydash-style transformations are directly expressible with ranges, algorithms and typed utility functions.                                                                                                                                                                                            |
| `fnc`              | `std::ranges`                                              |          **Stdlib** | Remove. If a missing range adaptor is genuinely important, consider `range-v3`, but C++23 should cover most Jesse usage.                                                                                                                                                                                                  |
| `pytest`           | GoogleTest + GoogleMock                                    |          **Native** | Recommended primary testing framework. GoogleMock will be particularly useful for venue adapters, clocks, signers, storage, REST clients and failure injection. Catch2 is a viable alternative but I would standardize on GoogleTest for this project.                                                                    |
| `requests`         | Boost.Asio + Boost.Beast                                   |          **Native** | Don't add `cpr` merely to imitate Requests. Write a small Jesse `HttpClient` facade over Asio/Beast so REST and WebSocket connectivity share the same networking stack.                                                                                                                                                   |
| `scipy`            | xtensor/Eigen + Boost.Math + small Jesse numerical kernels |          **Native** | Do **not** look for one giant SciPy replacement. Jesse currently uses narrow functionality such as relative extrema, FIR filtering, skew/kurtosis/MAD, rank correlation and Gaussian KDE. These are straightforward to implement/test individually. Boost.Math provides distributions and special functions. ([Boost][8]) |
| `statsmodels`      | Eigen + Jesse statistics code                              |          **Remove** | Current Jesse usage is essentially OLS for alpha/beta. Implement OLS via Eigen QR/SVD and calculate the intercept/slope directly. Pulling in a stats framework for this is unnecessary.                                                                                                                                   |
| `tabulate`         | `p-ranav/tabulate`                                         |          **Native** | Almost a direct conceptual replacement. Header-only, formatting/alignment, UTF-8 and Markdown/AsciiDoc exporters. ([GitHub][9])                                                                                                                                                                                           |
| `timeloop`         | Boost.Asio timers                                          |          **Native** | Use `boost::asio::steady_timer` with the same `io_context` as networking. It supports asynchronous waits and cancellation.                                                                                                                                                                                                |
| `websocket-client` | Boost.Beast WebSocket                                      |          **Native** | Use Beast for CEX/FX WebSocket clients. Beast provides a WebSocket implementation built on Asio and shares its async model. ([Boost][10])                                                                                                                                                                                 |
| `wsaccel`          | None                                                       |          **Remove** | Native Beast/WebSocket parsing removes the need for a Python WebSocket acceleration package.                                                                                                                                                                                                                              |
| `simplejson`       | `nlohmann/json` + `simdjson`                               |          **Native** | Use `nlohmann/json` primarily for config/control-plane serialization and JSON generation. Use `simdjson` for high-volume exchange payload parsing. `nlohmann/json` also supports MessagePack/CBOR if useful. ([GitHub][11])                                                                                               |
| `aioredis`         | `redis-plus-plus`                                          |          **Native** | Merge async and sync Redis dependencies into one C++ client. redis-plus-plus supports pools, Pub/Sub, pipelines, Redis Cluster/Sentinel, async and coroutine APIs. ([GitHub][12])                                                                                                                                         |
| `redis`            | `redis-plus-plus` + hiredis                                |          **Native** | Same answer. Do not maintain two Redis stacks.                                                                                                                                                                                                                                                                            |
| `fastapi`          | Drogon                                                     |          **Native** | Best fit for Jesse's control-plane API. Drogon provides asynchronous HTTP/WebSocket server functionality and supports Linux/macOS/Unix/Windows. ([GitHub][13])                                                                                                                                                            |
| `uvicorn`          | Drogon runtime                                             |          **Remove** | Drogon is both the framework and native HTTP server runtime; there is no Uvicorn equivalent you need separately.                                                                                                                                                                                                          |
| `websockets`       | Drogon server + Beast client                               |          **Native** | Drogon for dashboard/API WebSockets; Beast for outbound venue WebSockets.                                                                                                                                                                                                                                                 |
| `python-dotenv`    | `std::getenv` + Jesse config loader                        | **Stdlib/Internal** | Avoid another dependency. Environment variables are deployment overrides. TOML should be the primary config format. A tiny `.env` parser may be provided only for local development.                                                                                                                                      |
| `aiofiles`         | `std::filesystem` + bounded I/O thread pool                |        **Internal** | Filesystem access should not occur in the trading hot path anyway. Dispatch expensive file operations to a dedicated executor. Avoid Linux-only `io_uring` as the basic cross-platform abstraction.                                                                                                                       |
| `PyJWT`            | `jwt-cpp` + OpenSSL                                        |          **Native** | `jwt-cpp` is header-only and handles JWT creation/verification and standard signing algorithms. ([GitHub][14])                                                                                                                                                                                                            |
| `cryptography`     | OpenSSL + libsodium                                        |          **Native** | OpenSSL for TLS, X.509, hashes, HMAC, general public-key crypto. libsodium for high-level safe cryptographic primitives where suitable. Do not implement crypto primitives yourself.                                                                                                                                      |
| `ecdsa`            | OpenSSL EVP + `libsecp256k1`                               |          **Native** | Use OpenSSL for general EC algorithms. For Ethereum/Bitcoin secp256k1 operations, prefer Bitcoin Core's heavily optimized `libsecp256k1`. ([GitHub][15])                                                                                                                                                                  |
| `optuna`           | **Keep Optuna sidecar initially**; later Jesse HPO engine  |          **Hybrid** | There is no C++ library I consider an equivalent replacement for Optuna's study/trial/sampler/pruner/persistence model. NLopt and ensmallen are useful numerical optimizers but solve a different problem. Keep Optuna outside the trading process initially. ([Ensmallen][16])                                           |
| `ray`              | Taskflow + Jesse worker-process coordinator                |          **Native** | Jesse uses Ray mainly to parallelize independent optimization/Monte-Carlo workloads. Taskflow is a strong C++ local task scheduler, but I would execute backtest trials in separate worker **processes** for fault/state isolation. ([Taskflow][17])                                                                      |
| `eth-account`      | Trust Wallet Core + Jesse `Signer` interface               |          **Native** | Strong native option. Wallet Core is predominantly C++, supports Ethereum and transaction signing, and intentionally does not handle network communication—which fits your adapter architecture nicely. ([Trust Wallet Developer Documentation][18])                                                                      |
| `msgpack`          | `msgpack-c`                                                |          **Native** | Direct replacement. It has C and C++ implementations and uses the Boost Software License. ([GitHub][19])                                                                                                                                                                                                                  |
| `starkbank-ecdsa`  | OpenSSL / `libsecp256k1`                                   |          **Remove** | No reason to carry multiple ECDSA stacks. Standardize curve-specific crypto centrally.                                                                                                                                                                                                                                    |
| `jesse-rust`       | Native C++23 implementations                               |         **Rewrite** | Port every Rust kernel into the new `indicators`/`numeric` modules with golden numerical parity tests. No Rust dependency should remain in the final full rewrite unless a compelling kernel is intentionally retained.                                                                                                   |
| `mcp`              | Python MCP sidecar initially                               |          **Hybrid** | As of the current MCP SDK catalog, there is still no official C++ SDK; official SDKs include TS/Python/C#/Go/Java/Rust/etc. Community C++ implementations exist and some have pursued conformance/tiering, but I would not make one a foundational dependency yet. ([GitHub][20])                                         |
| `joblib`           | ONNX + MessagePack/Parquet + Taskflow                      | **Remove / Hybrid** | If sklearn training remains in the Python ML service, joblib can remain there only. C++ runtime models should use an interoperable format instead of Python pickle/joblib.                                                                                                                                                |
| `scikit-learn`     | ONNX Runtime + MLpack; Python training service initially   |          **Hybrid** | For deployment/inference, ONNX Runtime has a native C++ API and supports Linux/macOS. For native training, MLpack is a modern C++ ML library. But Jesse currently promises **any sklearn-compatible estimator**, so Python training must remain available initially if compatibility matters. ([ONNX Runtime][21])        |
| `matplotlib`       | Matplot++ or frontend rendering                            |          **Native** | For Jesse's generated PNG analytical charts, Matplot++ is the best native library I would consider. For interactive dashboard charts, C++ should send structured chart data and let the frontend render it. Matplot++ supports native C++ visualization and export backends. ([GitHub][22])                               |

---

# 2. The resulting native dependency stack

After consolidation, the 38 Python dependencies should **not** become 38 C++ dependencies.

I would expect the production C++ project to converge on approximately this:

| Area                           | Selected technology                           |
| ------------------------------ | --------------------------------------------- |
| Date/time                      | `std::chrono` + `date/tz` compatibility layer |
| CLI                            | CLI11                                         |
| General numeric arrays         | xtensor                                       |
| Linear algebra                 | Eigen                                         |
| Statistical distributions/math | Boost.Math                                    |
| Historical/tabular data        | Apache Arrow C++                              |
| Analytical queries             | DuckDB C API                                  |
| PostgreSQL                     | libpqxx                                       |
| Networking/event loop          | Boost.Asio                                    |
| HTTP/WS client                 | Boost.Beast                                   |
| REST/WS server                 | Drogon                                        |
| JSON parsing                   | simdjson                                      |
| JSON serialization             | nlohmann/json                                 |
| Redis                          | redis-plus-plus + hiredis                     |
| JWT                            | jwt-cpp                                       |
| TLS/general crypto             | OpenSSL                                       |
| high-level crypto              | libsodium                                     |
| secp256k1                      | libsecp256k1                                  |
| Ethereum signing               | Trust Wallet Core                             |
| MessagePack                    | msgpack-c                                     |
| Console tables                 | tabulate                                      |
| Test framework                 | GoogleTest/GoogleMock                         |
| Parallel research tasks        | Taskflow + Jesse process workers              |
| Native ML                      | MLpack                                        |
| ML inference                   | ONNX Runtime                                  |
| Static charts                  | Matplot++                                     |
| Python bridge                  | pybind11                                      |
| Temporary Python components    | Optuna, sklearn training, official MCP SDK    |

That is a much cleaner dependency boundary.

---

# 3. NumPy/Pandas/SciPy deserve special treatment

I would **not** try to rebuild a Python scientific environment inside C++.

For NumPy migration, `xtensor` is especially valuable because its API intentionally follows NumPy concepts including broadcasting and multidimensional arrays. It even has a NumPy-to-xtensor migration cheat sheet. ([GitHub][5])

However, Jesse's eventual hot path should look more like:

```cpp
struct CandleSeries {
    std::vector<Timestamp> timestamp;
    std::vector<double> open;
    std::vector<double> high;
    std::vector<double> low;
    std::vector<double> close;
    std::vector<double> volume;
};
```

rather than:

```cpp
xt::xarray<double> everything;
```

`xtensor` should be a **numerical tool**, not Jesse's domain model.

For pandas, Apache Arrow and DuckDB are better architectural matches than a pandas clone. Arrow already has a substantial native C++ implementation, while DuckDB explicitly recommends applications use its stable C API rather than depending on the internal C++ API. ([Apache Arrow][6])

---

# 4. SciPy can probably disappear completely

From the current Jesse usages I inspected, SciPy is being used for relatively narrow operations:

```text
argrelextrema
FIR/lfilter operations
skewness
kurtosis
median absolute deviation
Spearman/rank statistics
Gaussian KDE
```

I would port these directly into `jesse::stats`, `jesse::dsp`, and `jesse::indicators`.

For example:

```text
scipy.signal.argrelextrema
            ↓
jesse::indicators::relative_extrema()

scipy.signal.lfilter
            ↓
jesse::dsp::fir_filter()

scipy.stats.skew
            ↓
jesse::stats::skewness()

scipy.stats.kurtosis
            ↓
jesse::stats::kurtosis()

scipy.stats.median_abs_deviation
            ↓
jesse::stats::median_absolute_deviation()

scipy.stats.gaussian_kde
            ↓
jesse::stats::gaussian_kde()
```

Each implementation should have Python/SciPy golden vectors proving numerical parity.

That is preferable to importing a large scientific dependency for five small algorithms.

---

# 5. Statsmodels should definitely disappear

Current Jesse uses `statsmodels` for simple linear regression when calculating alpha/beta.

That becomes essentially:

```cpp
struct AlphaBeta {
    double alpha;
    double beta;
};

auto calculate_alpha_beta(
    std::span<const double> asset_returns,
    std::span<const double> benchmark_returns)
    -> AlphaBeta;
```

Internally:

```text
y = α + βx
```

using Eigen's QR/SVD solver.

There is no architectural reason to retain a statsmodels equivalent.

---

# 6. Optuna is one of the exceptions

I would **not** replace Optuna with NLopt.

NLopt provides native C/C++ numerical optimization APIs, while ensmallen provides algorithms such as L-BFGS, SGD, CMA-ES and simulated annealing. Those are useful libraries, but neither is really an Optuna-style HPO orchestration system with studies, heterogeneous search spaces, persistence, samplers and pruning. ([Ensmallen][16])

For the first rewrite:

```text
C++ research coordinator
        │
        │ trial request
        ▼
   Optuna service
      Python
        │
        │ parameters
        ▼
C++ backtest workers
        │
        │ fitness
        ▼
   Optuna service
```

This has a very useful property:

**Python never enters the trading-engine process.**

Later Jesse can implement native:

```text
RandomSampler
GridSampler
TPESampler
CmaEsSampler
BayesianSampler
Pruner
StudyStorage
```

and eliminate Optuna completely.

---

# 7. Ray is much easier to eliminate

Ray is being used to execute independent research workloads.

That maps naturally to:

```text
researchd
   │
   ├── worker process
   ├── worker process
   ├── worker process
   ├── worker process
   └── worker process
```

Within workers/coordinators, Taskflow can schedule CPU work. Taskflow provides a modern work-stealing task system for C++. ([Taskflow][17])

I would deliberately choose **process-level parallelism for backtests**, rather than simply replacing every `@ray.remote` with a C++ thread.

One crashed strategy should not terminate 31 other optimization trials.

---

# 8. Scikit-learn needs a compatibility strategy

This is the second major area where I would retain some Python temporarily.

Current Jesse's ML API explicitly accepts arbitrary sklearn-compatible estimators. You cannot preserve that contract using MLpack alone.

So make model training pluggable:

```text
                 ┌────────────────────┐
                 │ ModelTrainer       │
                 └──────────┬─────────┘
                            │
             ┌──────────────┴──────────────┐
             ▼                             ▼
    SklearnTrainer                 MlpackTrainer
      Python                         C++
             │                             │
             └──────────────┬──────────────┘
                            ▼
                        ONNX model
                            │
                            ▼
                   ONNX Runtime C++
                            │
                            ▼
                      Strategy
```

ONNX Runtime exposes a C++ API and is intended for cross-platform inference. MLpack provides native C++ implementations of many common ML techniques. ([ONNX Runtime][21])

This is substantially better than loading Python `.joblib` objects inside `traderd`.

---

# 9. MCP should also remain outside the engine initially

There is currently no official C++ SDK in the MCP project's published SDK list. Official SDKs cover TypeScript, Python, C#, Go, Java, Rust, Ruby, Swift, PHP and Kotlin. ([GitHub][20])

There are active community C++ implementations and conformance efforts, so this could change. ([GitHub][23])

For now:

```text
Claude / ChatGPT / IDE
          │
          ▼
       mcpd
      Python
          │
      HTTP/IPC
          │
          ▼
       apid
       C++
          │
          ▼
   Jesse services
```

MCP isn't on a latency-sensitive execution path, so rewriting it prematurely provides essentially no trading-performance benefit.

---

# 10. Python interoperability layer

For the handful of features that remain Python-based, use **pybind11**, but use it selectively.

pybind11 supports both exposing C++ into Python and embedding Python into a C++ process. ([Pybind11 Documentation][24])

My preference for Jesse is:

```text
Preferred
─────────

Python process
     │
 pybind11
     │
Jesse C++ shared library
```

rather than:

```text
Avoid for traderd
─────────────────

traderd C++
     │
embedded CPython
     │
Optuna/sklearn/etc.
```

In other words:

> **Expose C++ upward to Python; don't embed Python downward into the live trading engine.**

That isolates:

* Python crashes;
* GIL concerns;
* dependency conflicts;
* interpreter lifecycle;
* Python package security surface;
* memory behavior.

---

# 11. Final recommendation by migration status

I would target approximately this final state:

| Status                                          | Dependencies                                                                                                                                                                                                                                                                                             |
| ----------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Eliminate entirely**                          | `blinker`, `pydash`, `fnc`, `wsaccel`, `python-dotenv`, `statsmodels`, `joblib`, `starkbank-ecdsa`, `jesse-rust`                                                                                                                                                                                         |
| **Replace natively**                            | `arrow`, `click`, `numpy`, `pandas`, `peewee`, `psycopg2`, `pytest`, `requests`, `scipy`, `tabulate`, `timeloop`, `websocket-client`, `simplejson`, `aioredis`, `redis`, `fastapi`, `uvicorn`, `websockets`, `aiofiles`, `PyJWT`, `cryptography`, `ecdsa`, `ray`, `eth-account`, `msgpack`, `matplotlib` |
| **Temporarily retain behind a Python boundary** | `optuna`, `mcp`, parts of `scikit-learn`                                                                                                                                                                                                                                                                 |
| **Eventually make optional**                    | Python itself                                                                                                                                                                                                                                                                                            |

So the final production deployment could realistically become:

```text
traderd      100% C++
apid         100% C++
researchd    100% C++
worker       100% C++

mcpd         Python initially
ml-trainer   Python initially
optunad      Python initially
```

while **backtesting, simulation, indicators, market data, OMS, portfolio, risk, CEX/FX/DEX connectivity and live execution contain no Python at all**.

That is the dependency boundary I would use for the rewrite.

# 12. Dependencies introduced by implementation-readiness refinements

The professional-platform additions initially reuse the approved native stack: Eigen/Boost.Math and Jesse numeric kernels for portfolio/scenario calculations, existing Arrow/Parquet/DuckDB/storage ports for bitemporal and high-rate data, existing worker protocols for distributed locality, and existing auth/security contracts for model governance and TCA artifacts. They do not create a new mandatory core dependency.

Object-store clients, frontend frameworks, optimizer-specific solvers, remote-cluster infrastructure, post-link/PGO tooling, huge-page operating modes and kernel-bypass/user-space networking require owning ADRs and measured review before selection. Any candidate remains optional behind its module port, with the portable canonical path functional. `delivery/dependencies.md`, `architecture/low-latency-live.md`, `libs/storage/continuous-ingestion-and-compaction.md`, `libs/scheduler/distributed-and-data-locality.md` and `apps/dashboard.md` own the relevant reviews.

[1]: https://arrow.readthedocs.io/en/latest/?utm_source=chatgpt.com "Arrow: Better dates & times for Python — Arrow 🏹 1.4.0 documentation"
[2]: https://github.com/howardhinnant/date?utm_source=chatgpt.com "GitHub - HowardHinnant/date: A date and time library based on the C++11/14/17 <chrono> header · GitHub"
[3]: https://www.boost.org/latest/doc/html/signals2.html?utm_source=chatgpt.com "Chapter 33. Boost.Signals2"
[4]: https://cliutils.github.io/CLI11/index.html?utm_source=chatgpt.com "CLI11: Introduction"
[5]: https://github.com/xtensor-stack/xtensor?utm_source=chatgpt.com "GitHub - xtensor-stack/xtensor: C++ tensors with broadcasting and lazy computing · GitHub"
[6]: https://arrow.apache.org/docs/cpp/index.html?utm_source=chatgpt.com "C++ Implementation — Apache Arrow v25.0.0"
[7]: https://www.postgresql.org/download/products/2-postgresql-client-tools/?utm_source=chatgpt.com "PostgreSQL: Software Catalogue - Drivers and interfaces"
[8]: https://www.boost.org/library/master/math/?utm_source=chatgpt.com "Boost.Math (master)"
[9]: https://github.com/p-ranav/tabulate?utm_source=chatgpt.com "GitHub - p-ranav/tabulate: Table Maker for Modern C++ · GitHub"
[10]: https://www.boost.org/latest/libs/beast/doc/html/beast/using_websocket.html?utm_source=chatgpt.com "WebSocket"
[11]: https://github.com/nlohmann/json?utm_source=chatgpt.com "GitHub - nlohmann/json: JSON for Modern C++ · GitHub"
[12]: https://github.com/sewenew/redis-plus-plus?utm_source=chatgpt.com "GitHub - sewenew/redis-plus-plus: Redis client written in C++ · GitHub"
[13]: https://github.com/drogonframework/drogon?utm_source=chatgpt.com "GitHub - drogonframework/drogon: Drogon: A C++14/17/20 based HTTP web application framework running on Linux/macOS/Unix/Windows · GitHub"
[14]: https://github.com/Thalhammer/jwt-cpp?utm_source=chatgpt.com "GitHub - Thalhammer/jwt-cpp: A header only library for creating and validating json web tokens in c++ · GitHub"
[15]: https://github.com/bitcoin-core/secp256k1?utm_source=chatgpt.com "GitHub - bitcoin-core/secp256k1: Optimized C library for EC operations on curve secp256k1 · GitHub"
[16]: https://ensmallen.org/docs.html?utm_source=chatgpt.com "Documentation"
[17]: https://taskflow.github.io/showcase/?utm_source=chatgpt.com "Taskflow"
[18]: https://developer.trustwallet.com/developer/wallet-core?utm_source=chatgpt.com "Wallet Core | Trust Developers"
[19]: https://github.com/msgpack/msgpack-c?utm_source=chatgpt.com "GitHub - msgpack/msgpack-c: MessagePack implementation for C and C++ / msgpack.org[C/C++] · GitHub"
[20]: https://github.com/modelcontextprotocol/modelcontextprotocol/blob/main/docs/docs/2026-07-28/sdk.mdx?utm_source=chatgpt.com "modelcontextprotocol/docs/docs/2026-07-28/sdk.mdx at main · modelcontextprotocol/modelcontextprotocol · GitHub"
[21]: https://onnxruntime.ai/docs/get-started/with-cpp.html?utm_source=chatgpt.com "C++ | onnxruntime"
[22]: https://github.com/alandefreitas/matplotplusplus/blob/master/docs/white-paper.md?utm_source=chatgpt.com "matplotplusplus/docs/white-paper.md at master · alandefreitas/matplotplusplus · GitHub"
[23]: https://github.com/modelcontextprotocol/modelcontextprotocol/discussions/3095?utm_source=chatgpt.com "Proposal: IBM Zero-dependency C/C++ MCP SDK · modelcontextprotocol modelcontextprotocol · Discussion #3095 · GitHub"
[24]: https://pybind11.readthedocs.io/en/stable/advanced/embedding.html?utm_source=chatgpt.com "Embedding the interpreter - pybind11 documentation"

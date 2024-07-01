# Jesse source coverage and ownership map

## Purpose

This is the completeness ledger for the legacy rewrite. It maps the current Jesse repository to target owners without preserving the current architecture. Every source package must be represented here or explicitly excluded as generated/static content. Professional-platform capabilities beyond the legacy inventory are tracked separately in `architecture/implementation-gap-matrix.md`.

## Package mapping

| Jesse package or root area | Target owner | Required behavior |
| --- | --- | --- |
| `cli.py`, package startup | `apps/jesse`, `apps/apid` | Version/help, server startup, lifecycle, validation, clean shutdown. |
| `config.py`, `constants.py`, `enums` | `libs/core`, `libs/instruments`, module-owned enums | Typed immutable configuration, timeframes, modes, order/instrument concepts. |
| `helpers.py`, `utils.py` | Owning domain libraries | Split all operations by domain; no generic dumping ground. |
| `routes` | `libs/strategy/routing` | Immutable session routes/scopes, multi-instrument data subscriptions, validation. |
| `store` | Session-owned state in `libs/engine` and domain libraries | Candles, orders, positions, trades, books, tickers, logs, app state without globals. |
| `models` | Domain aggregates plus `libs/storage` records | Separate orders, fills, positions, closed trades, sessions, credentials, templates, charts, candles, books, tickers, trades. |
| `exchanges`, `services/api.py`, `services/broker.py` | `libs/execution`, `adapters/cex`, `libs/simulation` | Intents, order lifecycle, routing, simulated and live venue ports. |
| `candle_pipelines` | `libs/research/candle-pipelines` | Gaussian noise, Gaussian resampling, moving-block bootstrap, deterministic seeds. |
| `indicators` and `jesse-rust` calls | `libs/indicators`, `libs/numeric` | All 174 Python modules plus accelerated kernels and numerical parity. |
| `modes/backtest_mode.py` | `libs/engine`, `libs/simulation`, `libs/research/backtest` | Dense/sparse replay, gaps, warmup, fill order, liquidation, output generation. |
| `modes/import_candles_mode` | `adapters/marketdata`, `libs/marketdata`, `libs/storage` | Provider pagination, normalization, resume, cancellation, gap/quality policy. |
| optimize/Monte Carlo/significance modes | `libs/research` and `apps/researchd` | Job lifecycle, isolated workers, cancellation/resume, progress, results. |
| `research` public API | `libs/research`, Python bindings/sidecars | Candles, backtest, optimize, Monte Carlo, significance, ML. |
| `controllers`, `services/web.py` | `libs/api`, `apps/apid` | Versioned DTOs, controllers, authentication, status codes, downloads, WebSockets. |
| repositories and database/migrator services | `libs/storage` | Typed repositories, PostgreSQL migrations, retention, safe test schemas. |
| candle/historical/custom-import/symbol services | `libs/marketdata`, `adapters/marketdata`, `libs/storage` | Bars, observed gaps, custom CSV, provider contracts, catalogs, credentials. |
| order/position/closed-trade services | `libs/execution`, `libs/portfolio`, `libs/accounting`, `libs/analytics` | State machines, accounting, lifecycle, reports. |
| charts/metrics/report/live-chart services | `libs/analytics`, `libs/api`, frontend | Metrics, chart series/annotations, sanitized serialization, exports. |
| auth/credentials/notification services | `libs/auth`, `adapters/notifications` | Secret references, API auth, notifier ports and drivers. |
| logger/failure/progress/process/Redis/WS services | `libs/observability`, `apps`, `libs/api`, `libs/transport` | Structured telemetry, job status, process supervision, bounded fan-out. |
| LSP/strategy handler/installer | `apps/jesse`, strategy tooling | Strategy creation/edit/import, language tooling metadata, explicit installation workflow. |
| MCP package | `sidecars/mcpd` | Existing resource/tool surface over authenticated API, usage policy, dashboard links. |
| `static` | Existing dashboard distribution or separate frontend project | Served only by control plane; never linked into engine libraries. |
| tests and test strategies | `testing` | Golden fixtures, unit/property/integration tests, strategy facade contracts. |
| bundled Apex SDK blobs | Apex adapter migration input only | Replace with audited native protocol/signing integration; do not translate generated Python. |

## Legacy venue/data-provider inventory

Historical/import behavior exists for Apex, Binance, Bitfinex, Bybit, Coinbase, Gate, Hyperliquid, Kraken, KuCoin, and Lighter, plus custom files and Massive stocks/currencies/indices/futures. Each is represented under `adapters`; live support is promoted separately from historical support.

## Control-plane resource inventory

Plans must cover authentication, configuration, system/general info, feedback/error reporting, WebSocket connections, backtests, optimizations, Monte Carlo, significance tests, candle import/export/query/delete/purge, live sessions, orders, closed trades, strategies, route templates, period templates, open tabs, exchange keys, data-provider credentials, notification keys, AI-model metadata, logs, chart data/images, downloads, LSP configuration, and guarded end-to-end test endpoints.

## Research inventory

Required workflows include ordinary and isolated backtests, fast/full simulator equivalence, benchmark runs, hyperparameter optimization with train/test data, trade-order and candle-path Monte Carlo, rule significance/bootstrap simulation and plots, ML feature/label collection, classification/regression training compatibility, model loading/inference, and synthetic candle pipelines.

## Exclusions

Generated dashboard bundles, images, vendored/generated SDK source, Python package boilerplate, and implementation-specific caches are not translated. Their user-visible contracts, licenses, or adapter requirements remain covered by the owning plans.

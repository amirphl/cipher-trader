# Detailed legacy feature migration matrix

## Purpose

This matrix expands `source-coverage.md` so every named Jesse subsystem has a destination. It is a traceability inventory, not permission to translate files one for one.

## Root modules and foundational packages

| Current source | Target plan |
| --- | --- |
| package startup and `cli.py` | `apps/cipher.md`, `apps/apid.md` |
| `config.py`, `constants.py`, `enums` | `libs/core/configuration.md`, instrument/marketdata/execution-owned enums |
| `helpers.py`, `utils.py` | Split across core time/identity, instruments, marketdata, numeric, risk, analytics, and app tooling |
| `exceptions` | `libs/core/errors-and-encoding.md` plus module-specific error domains |
| `info.py` exchange/timeframe metadata | `libs/instruments/catalog-and-capabilities.md` and adapter manifests |
| factories/testing utilities | `tests/fixtures.md` and domain-specific test builders |
| custom JSON and dynamic NumPy array | API/storage encoding and `marketdata/bars-and-warmup.md`; no generic legacy library port |
| `routes` global router | immutable strategy scopes/subscriptions in `strategy/context-and-scopes.md` |

## Models and state

| Current model/state | Target owner |
| --- | --- |
| Order and orders state | execution order domain/OMS; PostgreSQL query record |
| Position and positions state | portfolio positions/lots; valuation; accounting margin inputs |
| ClosedTrade and closed-trade state | analytics trade derivation; storage record |
| Candle and candle state | marketdata bars/series; Parquet dataset; optional query record |
| Trade, Ticker, Orderbook and their states | marketdata normalized events/bounded state; historical storage |
| Exchange, SpotExchange, FuturesExchange and exchange state | split into instruments, execution ports, portfolio, accounting, risk, and simulation policies |
| Route | strategy scope/subscription compatibility record |
| BacktestSession | API job resource, research coordinator, PostgreSQL metadata, artifact references |
| OptimizationSession | API job resource, optimization workflow, study/trial storage |
| MonteCarloSession and child sessions | API job hierarchy, Monte Carlo workflow, scenario artifacts |
| SignificanceTestSession | API job resource, significance workflow, result/chart artifacts |
| LiveSession | trader supervisor/session lifecycle and API/storage metadata |
| LiveChart/LiveEquitySnapshot | analytics observations, time-series storage, API chart queries |
| Log | observability record and storage query model |
| ExchangeApiKeys, DataProviderCredentials, NotificationApiKeys | auth secret references/schemas and metadata repositories |
| AiModel | ML artifact registry metadata; never plaintext API key storage |
| Option legacy JSON record | classify/migrate as generic saved option/config metadata; financial OptionSpec belongs to instruments |
| PeriodTemplate, RouteTemplate, OpenTab | control-plane preference/template repositories and API resources |
| App/log state | session runtime and observability; no global mutable store |

## Trading and market-data services

| Current service | Target owner |
| --- | --- |
| API driver singleton, broker, exchange service | execution OMS/EMS/routing plus CEX/simulation adapters |
| order service | order domain and OMS state machine |
| position service | portfolio lots/positions and accounting postings |
| closed-trade service | analytics trade derivation |
| candle service | marketdata bars, warmup, aggregation, subscriptions, storage adapters |
| custom candle import | custom-files adapter and dataset staging |
| historical contracts/registry/providers | marketdata provider ports and adapters |
| symbol catalog | instrument catalog plus provider/venue discovery adapters |
| simulation assumptions | instrument/account/simulation typed policy |
| cache | explicitly owned bounded caches; no general global cache service |

## Research and analytics services

| Current service/module | Target owner |
| --- | --- |
| backtest mode and research backtest | engine canonical replay, simulation models, research backtest coordinator |
| optimize mode/research optimize/fitness | optimization workflow, worker protocol, Optuna sidecar |
| Monte Carlo mode/research modules | Monte Carlo workflow, pipelines, worker processes, analytics |
| significance test mode/research modules | significance workflow, signal simulation, numeric statistics, charts |
| candle pipelines | research candle-pipeline package |
| research candles/import APIs | research facade over marketdata/storage/import jobs |
| research ML and Strategy ML methods | research ML contracts, strategy feature/inference services, trainer sidecar |
| metrics | analytics metrics and numeric kernels |
| charts, live chart service, report | analytics report/chart observations, API queries, optional frontend/Matplot++ rendering |
| table/progressbar | CLI/application presentation only |
| multiprocessing/process manager | `researchd` supervision and worker protocol; `traderd` session supervision |

## Persistence and operational services

| Current service/repository | Target owner |
| --- | --- |
| database and migrator | storage PostgreSQL and migration packages |
| candle repository | Parquet historical store plus PostgreSQL metadata; compatibility query path |
| order and closed-trade repositories | PostgreSQL typed repositories |
| live session/equity/chart repositories | session metadata and time-series/artifact repositories |
| data-provider credential repository | auth metadata/secret references and storage |
| period/route template and open-tab repositories | control-plane repositories |
| Redis service | optional API/job fan-out/cache adapter; never trading state |
| logger/failure/file services | observability, typed session failure, safe artifact storage/download |
| notifier | notification adapters and async delivery |
| environment service | application configuration/provenance |
| installer/LSP/strategy handler/strategy service | CLI strategy tooling and project services |
| Jesse Trade feedback/report/general-info integrations | control-plane external client with privacy/auth policy |
| E2E database service | test-only administration with explicit safe-schema guard |

## Controller and API families

| Current controller | Target API resource/service |
| --- | --- |
| auth | identity/session auth and shutdown authorization |
| system | health/build/general info, feedback and diagnostic reporting |
| config | versioned configuration snapshots and validation |
| strategy | strategy package create/read/write/fork/import/delete and external catalog |
| candles | datasets, custom preview/import, provider import status, query/export/delete/purge |
| exchange | venue/instrument catalog search and credential metadata |
| data-provider credentials | provider credential status/store/validate/delete |
| notifications | notification credential/config resources |
| AI model | model/artifact provider metadata with secret references |
| backtest | research job lifecycle, logs, charts, strategy artifacts, notes and purge |
| optimization | optimization job lifecycle, resume/rerun, candidates/logs/notes and purge |
| Monte Carlo | parent/child job lifecycle, equity/results/logs/notes and purge |
| significance test | job lifecycle, chart/results/code/notes and purge |
| live | live/paper/shadow lifecycle, logs/charts/orders/equity/notes and purge |
| order and closed trade | detail/history queries with stable pagination/filtering |
| route and period templates | preference/template CRUD and last-used ordering |
| tabs | control-plane workspace preference ordering |
| files | authorized streaming artifact/key compatibility import/export |
| WebSocket | authenticated cursor-based subscriptions |
| LSP | strategy tooling configuration metadata |
| E2E | compiled/registered only in test mode with safe database scope |

## Import-driver packages

The Apex, Binance, Bitfinex, Bybit, Coinbase, Gate, Hyperliquid, Kraken, KuCoin, and Lighter packages map to the corresponding CEX plan and shared exchange historical importer. Mainnet, testnet, spot, US-regional spot, USDT/USDC perpetual, and other product variants are separate capability records, not subclasses used as domain models.

## MCP package

Manager/server/config, resources, agent-rule synchronization, usage metering, tool registration, and tool services map to `sidecars/mcpd.md`. The preserved surface includes status/greeting, strategies, indicators, configuration, credentials, candles/catalog/import, backtests, optimization, Monte Carlo, and significance tests. All operations call authenticated `apid` contracts.

## Test corpus ownership

Jesse unit and strategy tests seed `tests/unit.md`, `tests/parity.md`, and `tests/property.md`. Historical contract/import tests seed adapter and integration contracts. Session failure/config-scope tests seed API/research worker tests. Sparse/gap/simulator/real-strategy tests are mandatory parity gates. MCP and E2E database tests seed sidecar and end-to-end security suites.

## Completion rule

Before coding begins, an exact pinned-file inventory must link each non-generated Jesse source/test file to one row above, an indicator catalog entry, an adapter plan, or a written exclusion. New Jesse baseline changes are either incorporated and re-frozen or excluded by an approved scope decision.

# `cipher` CLI application plan

## Scope

Provide the user-facing command line for version/help, local environment diagnostics, configuration validation, database migration commands, service start/stop/status, strategy scaffolding/import/export, data import/export, research job submission, and compatibility utilities.

## Design

clap owns parsing and help generation. Each command builds a typed request and invokes an application service or authenticated API client; commands do not call domain internals or repositories directly. Interactive output is human-readable, while a stable machine-readable mode exposes versioned results and exit codes. Secret values are accepted through safe references or protected prompts and are always redacted.

The `cipher run` experience remains familiar: validate the current project, report versions, run explicitly requested migrations, start or connect to `apid`, and print the dashboard address. Unlike the legacy startup, it does not silently install packages, mutate the operating system, start Python inside the trading process, or bind publicly by default.

## Commands to plan

- Service lifecycle: start, stop, status, health, logs, and foreground modes.
- Project/strategy: initialize, list, create, validate, package, and inspect metadata.
- Data: provider/catalog search, import, resume, verify, export, and purge with dry-run.
- Research: reproducible backtest, benchmark, optimize, Monte Carlo, significance, feature calculation, and ML data/model operations.
- Live controls: create paper/shadow/live session, inspect, reconcile, pause exposure, cancel, flatten, terminate, inspect fencing/failover and run authorized restore drills.
- Portfolio/execution: inspect targets/allocation/netting, validate/rebalance, control execution algorithms and view TCA/scenario risk.
- Models/data operations: approve/deploy/rollback models, inspect drift, validate alternative-data point-in-time quality and inspect/compaction/restore datasets.
- Operations: config validate/show, database migrate/status, plugin list/inspect/verify, doctor, version, licenses/SBOM.

The batch surface includes `data import/validate/query`, `backtest run`, `optimize run`, `monte-carlo`, `replay`, `benchmark`, `config validate`, and `doctor`. Every UI workflow should ultimately invoke the same application commands. Stable `--output json`, `--output msgpack`, and dataset/result-appropriate `--output parquet` modes use versioned schemas; unsupported format/command combinations fail explicitly.

## Dependencies and boundaries

Depend on `libs/api`, `libs/core`, `libs/auth`, and CLI-specific formatting; communicate with services over authenticated local IPC/HTTP. The CLI may load no venue plugin and may never possess a DEX private key. `comfy-table` is optional for rich console tables.

## Migration and verification

Map current Click commands and startup behavior, preserve scripts that users rely on through aliases and deprecation messages, and document intentional safety changes. Golden CLI tests cover parsing, output schemas, exit codes, redaction, unreachable services, invalid configs, and shutdown. Completion requires equal workflows for Linux/macOS and no hidden OS mutation.

### Startup configuration validation

Run `cipher config validate --file startup.toml --output json` to validate a UTF-8 TOML file of up to 65,536 bytes. The IP-01 startup schema accepts these keys.

```toml
schema_version = 1
log_level = "info"
```

The version is required. The optional log level defaults to `info` and also accepts `debug`, `warning`, `error` and `critical`. Unknown keys, duplicate keys and unsupported values fail with exit code 2. A successful JSON report contains the canonical configuration digest. An explicit default has file provenance and therefore a different digest from an omitted default.

# Dashboard and research/operations frontend plan

## Scope

Provide a versioned frontend over authenticated `apid` REST/WebSocket contracts. The existing Jesse dashboard remains a compatibility input. The frontend owns presentation and user interaction only; it cannot mutate session memory or bypass application commands.

## Operational workspaces

- Order/execution blotter with parent algorithms, child orders, revisions, fills, rejects, ambiguous submissions, cancel/replace, and controlled kill/flatten actions.
- Portfolio and capital allocation with gross/net strategy attribution, targets versus actuals, cash/margin/collateral, currencies, factors, and liquidity.
- Scenario-risk views for VaR/expected shortfall, stress/reverse stress, margin/liquidation impact, stale inputs, and breached limits.
- Reconciliation and session health with discrepancies, cursors, recovery/fencing state, durability gaps, and operator resolution workflow.
- Dataset catalog/quality/lineage, import/backfill/compaction status, revision comparison, and point-in-time query inspection.
- Experiment comparison with manifests, parameters, metrics, statistical uncertainty, parameter stability, artifacts, and reproduction command.
- Strategy/model/plugin deployment with signatures, approval, shadow/canary, drift, rollback, and audit.
- Interactive record/replay debugging with boundary stepping, event causation, state/ledger/order inspection, breakpoints, and redacted bundle export.

Research workspaces retain backtest, benchmark, optimization, Monte Carlo, significance, feature/ML, charts, reports, and notebook interoperability. Every display identifies mode, data/model/config versions, quality/staleness, and hypothetical versus authoritative values.

## Interaction and performance

Use cursor-based snapshot/delta subscriptions with bounded client queues and resumption. Large charts/tables use server-side filtering, windowing, aggregation, and downloadable Parquet/CSV/JSON artifacts. Slow rendering never applies backpressure to trading.

Destructive/live controls require role/permission, expected resource version, confirmation appropriate to blast radius, idempotency key, and visible outcome. The UI never assumes an action succeeded because a request was accepted.

## Verification

Browser/end-to-end tests cover auth/RBAC, cursor resume, stale/conflicting versions, action failure, redaction, large data, accessibility, timezone/unit display, finite/null values, and service outage. Contract tests share DTOs with CLI/API. Visual correctness is tested with deterministic fixtures, while backend correctness remains independent of browser success.

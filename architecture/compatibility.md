# Compatibility and migration policy

## Compatibility baseline

Pin one exact Jesse commit before implementation. Archive its version, dependency lock, tests, representative strategies, REST/WS descriptions, database shapes, and deterministic fixtures. The baseline includes current dense and sparse replay, partial fills, order conflict rules, spot/futures accounting, cross/isolated margin, liquidation, strategy lifecycle hooks, charts, reports, research workflows, and failure/session behavior.

## Behavior classification

Every observed behavior receives one label:

- Required parity: user-visible behavior intentionally preserved.
- Corrected behavior: a documented legacy defect replaced by a specified rule.
- Legacy-adapter behavior: preserved only at the API or strategy facade.
- Removed behavior: obsolete coupling or implementation detail with an explicit migration path.
- Deferred behavior: retained through a sidecar or compatibility process until native replacement.

Known defects are not silently encoded as requirements. Any change to fills, order timestamps, fees, PnL, liquidation, bars, indicators, or metrics needs an ADR and before/after fixture.

## Compatibility surfaces

The primary surfaces are strategy lifecycle/SDK, plugin ABI, research behavior, REST payloads, WebSocket topics, journal/dataset/alternative-data/config/worker schemas, portfolio/allocation/execution-algorithm snapshots, scenario/model/calibration/TCA artifacts, exported reports/files, historical imports, persisted sessions, indicator values, frontend/operator workflows and CLI workflows. Each public contract is independently versioned with its own compatibility/deprecation window; a product version only identifies a tested combination. Database and physical compaction schemas migrate through repositories/manifests and are not domain APIs.

## Legacy adapter

`libs/api` provides an isolated version-1 translation layer that maps current dashboard shapes to new typed commands and responses. `SimpleStrategy` provides the familiar Jesse strategy facade over the new strategy context and OMS. Python research users may call the C++ shared library through pybind11 during transition. None of these adapters may reintroduce global state or float accounting.

## Cutover

Run Python and C++ in differential backtest, paper, and shadow modes. Promote a feature only after fixture parity, recovery tests, performance budgets, operator documentation, and rollback are ready. Live cutover begins with one venue and small isolated accounts. The Python system remains a rollback path until reconciliation and accounting evidence is stable.

## Completion criteria

`COMPATIBILITY.md` and `BEHAVIOR.md` are populated from executable evidence; every legacy public surface is mapped; parity exceptions are approved; deterministic result descriptors are stored; and removal of Python/Rust components happens only after their mapped capability passes its gate.

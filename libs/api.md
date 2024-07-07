# `api` library plan

## Responsibility

Own versioned transport-neutral DTOs, validation, commands, queries, resource schemas, pagination/filtering, problem details, WebSocket topic envelopes, compatibility translations, and links between control-plane resources.

## Resource model

Cover configuration snapshots; strategies/plugins; instruments/venues/catalogs; credentials; datasets/import jobs; backtest/benchmark/optimization/Monte Carlo/significance/ML jobs; live/paper/shadow sessions; orders/fills/trades/positions/ledger/risk/reconciliation; portfolio targets/allocation/netting; execution algorithms/TCA; scenario risk; model governance/drift; charts/logs; templates/tabs; model metadata; notifications; system health/build/license data; and exports.

Long operations use draft/create, validate/update, run, cancel/terminate, resume/rerun, inspect/list, annotate, and purge transitions as appropriate. Commands carry idempotency and expected-version fields. Lists define stable sort, cursor or offset semantics, filters, and bounded limits.

## Compatibility

Version 1 adapters preserve useful Jesse route and payload shapes, including primarily POST-based endpoints, tokenized downloads, chart sanitization, and current session notes/state flows. Version 2 uses normalized types and avoids exchange/market-type strings. Legacy quirks remain isolated and are marked for removal.

## WebSockets

Topics use versioned envelopes, sequence/cursor, snapshot plus delta semantics, bounded client queues, resubscription, authorization, and slow-consumer policy. Execution facts are never lost because a dashboard client is slow.

## Verification

Schema/contract tests cover every controller family, negative validation, auth, status mapping, finite numbers, pagination, idempotency, concurrency versions, WS recovery, and backward compatibility. DTOs do not depend on Drogon, PostgreSQL, or domain internals.

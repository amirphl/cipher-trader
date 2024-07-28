# `apid` control-plane application plan

## Scope

Serve versioned REST and WebSocket APIs, authenticate users, manage configuration and sessions, query reports, coordinate other processes, and optionally serve the existing dashboard bundle or the planned `apps/dashboard` frontend. It does not own live trading state and its failure must not terminate `traderd`.

## API composition

Drogon hosts request routing, middleware, REST responses, server WebSockets, file streaming, and static assets. Controllers translate DTOs to application commands/queries. They use typed services and repositories rather than domain mutation. Version 1 preserves selected Jesse contracts; version 2 exposes clean resource-oriented contracts.

Resource families cover auth, system health/info, configuration, strategies, plugins, instruments/catalogs, credentials, data sets/alternative data/imports/compaction/restore, backtests, optimizations, Monte Carlo, significance tests, portfolio targets/allocation/netting, execution algorithms/TCA, scenario risk, model governance/drift, live/paper/shadow sessions, reconciliation/failover, orders, fills, trades, positions, ledgers, risk, charts, logs, templates, tabs, models, downloads, notifications, frontend workspaces and guarded test administration.

## Process interaction

Long-running operations are persisted as jobs before submission to `researchd` or `traderd`. Commands include idempotency keys and correlation IDs. Process unavailability yields explicit retryable status, not an assumed success. WebSocket updates are derived from persisted/job/session observations and can resume from a cursor.

## Security and operability

Bind to loopback by default. Enforce TLS for remote use, auth on REST/WS/downloads, RBAC, request and upload limits, rate limiting, CORS/CSRF policy, audit records, safe filenames, and redaction. Readiness reports dependencies individually. Redis may assist fan-out or ephemeral job notifications but is never trading state.

## Verification

Contract tests snapshot legacy and v2 schemas, status codes, auth combinations, pagination/filtering, JSON finite-number sanitization, WebSocket resume/backpressure, streaming downloads, static-route precedence, test-route guards, and service outages. The server passes without any in-process engine singleton.

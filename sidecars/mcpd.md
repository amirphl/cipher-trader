# `mcpd` sidecar plan

## Scope

Preserve Jesse's MCP capabilities using the official Python SDK until a conformant, maintained Rust option is accepted. Expose tools/resources for status, configuration, strategy creation/read/write, indicator discovery, credentials, candles/imports, backtests, optimization, Monte Carlo, and significance testing.

## Boundary

The sidecar is an authenticated client of `apid`; it does not import or mutate engine globals, repositories, project files outside configured roots, or credentials directly. Draft/create/update/run/cancel/purge operations use the same API contracts as dashboard/CLI. Dashboard links are derived from configured public URL and session IDs.

## Policy

Retain usage-meter/plan policy as an optional control-plane service with clear offline behavior. Tool schemas have versions, conservative defaults, validation, timeouts, and actionable error translation. Agent-rule synchronization is a CLI/project-tooling concern and requires explicit path safety.

## Verification and sunset

Contract tests compare current MCP tools/resources, auth failure, usage limits, API timeouts, session state transitions, and unsafe path inputs. Replacement is allowed only when a Rust SDK meets protocol conformance, maintenance, security, and ecosystem criteria; latency alone is not a reason because MCP is off the trading path.

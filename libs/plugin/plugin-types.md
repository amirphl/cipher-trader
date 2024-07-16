# Plugin type contract submodule plan

Define separate minimal ABI function tables and host services for strategy, venue, market-data, alternative-data, risk/scenario, portfolio-optimizer, indicator, execution-mechanism/algorithm, notification, model-runtime and signer plugins. Shared manifest/ABI mechanics do not imply one oversized base interface.

Strategy plugins receive scoped event/context calls; venue and market/alternative-data plugins publish normalized facts and advertise capabilities; risk/scenario and optimizer plugins receive read-only snapshots and return typed decisions/diagnostics; indicator plugins expose metadata and deterministic kernels; execution plugins add typed mechanism/algorithm handling through allocation/risk/OMS; notification plugins receive redacted messages; model runtimes consume signed validated artifacts and ordered features; signer plugins receive validated signing requests and return signatures/public identity.

Each type defines thread/callback, allocation, cancellation, state snapshot/migration, permission, configuration, error, and version rules. Cross-type dependency requires a manifest edge and host mediation. Conformance suites and fixture plugins cover success, failure, old/new versions, cleanup, and forbidden access.

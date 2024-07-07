# WebSocket and legacy API submodule plan

Define versioned topic envelopes with sequence/cursor, timestamp, correlation, payload version, snapshot/delta marker, and resumption. Topics include job/session state, progress, logs, charts, orders/fills, execution algorithms/TCA, targets/allocation/netting, portfolio/actual/scenario risk/health, model drift/approval, reconciliation/failover, import/compaction/restore status, and system notices. Per-client queues are bounded with explicit coalesce/disconnect policy.

The legacy adapter preserves selected current endpoint prefixes, POST-centric operations, tokenized download/chart access, response shapes, and dashboard expectations while mapping to new services. Static dashboard serving has lowest routing precedence. E2E reset/seed/inspect routes exist only under strong test-environment and schema guards.

Tests cover auth, resume after disconnect, lost cursor/snapshot fallback, slow clients, ordering, duplicate delivery, schema negotiation, static conflicts, and every legacy controller family. A dashboard outage never affects session event processing.

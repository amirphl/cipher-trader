# `observability` library plan

## Responsibility

Own structured logging contracts, Prometheus metric definitions, OpenTelemetry trace integration, correlation propagation, audit-event schemas, redaction, health observations, and sinks/buffering outside the hot path.

## Correlation

Records may carry session, strategy, venue, account, instrument, order, fill, trade, job, request, transaction, and reconciliation IDs plus event/journal sequence. Names and cardinality budgets are centrally registered. User-controlled values cannot become unbounded metric labels.

## Signals

Logs cover lifecycle, order facts, targets/allocation/netting, execution algorithms, reconciliation, actual/scenario risk decisions, model governance/drift, data quality/alternative revisions, ingest/compaction, adapters, research progress, failover/restore and failures. Metrics include event queue depth/processing lag, watermark/source age, market-data age, order-ack and strategy/allocation/risk latency, CPU/RSS/page faults, reconnects, clock offset, journal/database lag and durability gap, processed/dropped/coalesced events, reconciliation failures, compaction debt/cache/object-store health, worker outcomes, model/feature drift and backtest throughput. Traces focus on control/network paths and sampled order lifecycles; deterministic research output never depends on tracing.

## Audit and durability

Security/config/risk/live-control actions emit tamper-evident audit records through storage ports. Logging failure cannot block the session indefinitely; critical audit or durability failure activates explicit policy. Secrets and private strategy content are redacted by type and tested.

## Verification

Test schemas, redaction, correlation propagation, queue overflow, sink outage, rotation, cardinality bounds, deterministic-mode neutrality, and latency overhead. Golden JSON verifies stable field names. Operational dashboards and alert rules are planned before live pilot.

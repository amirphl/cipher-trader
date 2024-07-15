# Logs, metrics, traces, and audit submodule plan

Define structured event names/fields and severity, Prometheus metric names/types/labels, trace span conventions, correlation propagation, and audit record schemas. Required correlation IDs include session, strategy, venue, instrument, account, order/fill/trade, job, request, transaction, and journal sequence where applicable.

Queues/sinks are bounded. Low-priority logs may sample/drop with counters; execution/audit facts follow durable policy and never masquerade as ordinary logs. Metric labels have strict cardinality rules. Strategy messages and external payloads are length-limited and redacted.

Tests snapshot schemas, scan secrets, verify context propagation across process/network/plugin boundaries, simulate sink outage/rotation/backpressure, and benchmark hot-path overhead. Operational dashboards cover data lag, order latency, queues, reconciliation, risk, journal, worker health, and research throughput.

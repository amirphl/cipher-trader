# Frontend and operator-workflow test plan

Use deterministic API/WebSocket fixtures for order/algorithm blotters, targets/allocation/netting, portfolio/scenario risk, reconciliation, dataset lineage, experiments, model/plugin deployment and record/replay debugging. Verify mode, quality, staleness, model/config/data versions and hypothetical/authoritative labels on every relevant view.

Browser workflows cover authentication/RBAC, snapshot/delta resume, large table/chart windowing, units/timezones, finite/null values, accessibility and redaction. Live/destructive commands test expected-version conflicts, idempotency, authorization, confirmation and accepted-versus-completed outcomes.

Operator drills exercise stale feed/account, ambiguous order, reconciliation mismatch, kill/flatten failure, failover/fencing, backup restore, model rollback and site recovery. The UI reports failure truthfully and never infers venue success from command acceptance.

Fault tests terminate `apid`, browsers and reporting stores while `traderd` continues safely. Slow clients and rendering load cannot increase authoritative session queue loss or callback latency beyond the approved isolation budget.

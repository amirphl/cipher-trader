# Runtime health submodule plan

Define typed health observations and aggregation for event lag, source watermark/heartbeat age, feed/account age, queue depth, order acknowledgements, strategy/allocation/risk callbacks, CPU/RSS/page faults, reconnects, clock offset, journal lag/durability gap, database/object-store lag, compaction debt/cache health, scenario/model freshness and drift, reconciliation/fencing/failover/backup-restore status and dependency status. Each signal has units, sampling policy, cardinality budget and healthy/degraded/failed thresholds.

Health is an immutable input to risk, reconciliation and graceful-degradation policy; observability does not decide trading actions. Dashboards and alerts expose current value, trend and last transition cause. Injected-clock tests cover threshold hysteresis, missing samples and overload without making telemetry a hot-path blocker.

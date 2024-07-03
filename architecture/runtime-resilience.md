# Runtime resilience and failure-policy plan

## Isolation model

The data plane—feed normalization, session engine, strategy, risk, OMS and execution—must continue independently of dashboard, API, report, chart, PostgreSQL query and optional cache failures. Control-plane commands cross bounded, authenticated ports; they never share mutable session state.

## Explicit failure policy

Every dependency and queue declares criticality, timeout, backpressure policy, degraded mode, recovery trigger and operator signal. Required defaults include: chart/cache failure does not stop trading; database failure journals locally; stale market data blocks new exposure; stale account data fails closed; execution failure cancels where safe and reconciles; lossless facts are never dropped.

Resource quotas cover CPU, memory, workers, subscriptions, file descriptors and disk. Exhaustion is observable and scoped to a tenant/session where possible. Shutdown drains or checkpoints according to durability class. Strict journal exhaustion blocks new transmission and never silently enables low-latency durability. Failover uses the external fencing and backup/RTO/RPO contracts in `architecture/high-availability-and-disaster-recovery.md`; compaction and research pressure receive quotas so they cannot starve live ingest or trading.

## Verification

Chaos scenarios inject disconnects, timeouts, duplicate/out-of-order facts, process death, disk-full, clock jumps and dependent-service outages. Completion requires a reviewed failure matrix, deterministic recovery state, no control-plane-to-data-plane failure propagation and health evidence explaining every degraded decision.

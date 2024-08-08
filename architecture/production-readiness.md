# Production-readiness evidence plan

## Evidence ledger

Production readiness is a collection of versioned evidence, not a milestone assertion. Required entries cover deterministic event execution and watermark closure, resolved accounting reconciliation, canonical/accelerated parity and eligibility fallback, complete book-gap detection, no silent loss of critical market data, manifest-based research reproduction, worker-count-independent Monte Carlo, live restart/reconciliation, isolated strategy crash survival, feed fail-safe behavior and control-plane isolation. Additional entries cover conserved portfolio targets/netting and virtual attribution, crash-safe execution algorithms, independent ex-ante scenario-risk references, model approval/drift/rollback, bitemporal alternative-data leakage prevention, atomic ingest/compaction, fenced failover and measured backup/site-restore RTO/RPO.

Performance entries cover replay throughput, dispatch/allocation/risk latency percentiles through p99.99, order-book update rate, execution-algorithm overhead, bounded hot-path allocations, strict versus low-latency journal budgets, ingest/compaction and recovery/failover times under interference. Calibration entries cover real order/fill/queue/latency/cost validation and sensitivity ranges. Safety entries cover ASan/UBSan, targeted TSan, parser fuzzing, modeled state-machine transitions, plugin ABI checks, signed artifacts/models, SBOM and dependency/license scans.

## Gate operation

Owners define targets on representative hardware before promotion; example values in `extra.md` are illustrative rather than commitments. Every result records build, hardware, profile, dataset and tool version. A waiver names owner, reason, risk, expiry and remediation. No unresolved Tier 0 correctness or security failure is waivable for a production release.

Initial native implementation evidence is tracked in `delivery/evidence/ip-00-ip-01.md`; exact-value/schema evidence and threat analysis are tracked in `delivery/evidence/ip-02.md` and `architecture/threat-models/ip-02.md`. The blocked external oracle, unavailable Conan lockfile and unrun remote/formatting gates remain open and provide no production-readiness evidence.

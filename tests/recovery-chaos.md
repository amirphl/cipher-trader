# Recovery and chaos test package plan

Inject process termination before/after intent journal, network send, ack/fill receive, ledger post, snapshot write/rename/fsync, database commit, dataset/compaction publication, job launch/result, algorithm child command, model/config activation, failover epoch and reconciliation repair. Compare recovered state to uninterrupted reference where outcome is knowable.

Faults include market/account/REST/WS/FIX/RPC disconnect, sequence gap, delayed/duplicate/out-of-order events, stale streams, clock drift, database/Redis/log/metric outage, full disk/journal failure, corrupt/torn records, strategy/plugin/worker crash, queue saturation, conflicting venue truth, active/standby split-brain, stale/corrupt backups, site loss and object-store/compaction failure. Restore drills measure approved RTO/RPO and prove only one fenced transmitter can become active.

Acceptance requires no silent execution loss, no duplicate logical order/posting, explicit ambiguity, fail-closed exposure policy, idempotent repeated recovery, isolated failures, and usable operator diagnostics. A release candidate passes extended soak with randomized fault schedules.

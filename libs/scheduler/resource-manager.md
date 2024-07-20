# Resource-manager submodule plan

Track CPU slots/sets, memory, job count, subscriptions, file descriptors, disk quota and future accelerator capacity by tenant/session/job. Admission is atomic; leases expire/reconcile after worker loss.

Policies define priority, fairness, reservation, overcommit prohibition and graceful pressure responses. Metrics expose requested, reserved and actual use. Fault tests cover orphan leases, partial acquisition and quota exhaustion without cross-session failure.

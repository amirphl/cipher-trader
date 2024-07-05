# Linux performance operations plan

Document safe diagnostic recipes for CPU profiling (`perf`/FlameGraph), kernel/network observation (BPF/bpftrace, `ethtool`), system-call diagnosis (`strace`) and affinity/NUMA experiments (`taskset`, `numactl`). Add cpuset/cgroup and IRQ placement, frequency/power/thermal state, cache-line/false-sharing and TLB/page-fault analysis, huge-page evaluation, PTP/NIC timestamp validation, PGO/post-link measurement and optional kernel-bypass diagnosis. Each recipe states privileges, overhead, production risk, expected artifacts and rollback.

Guidance begins from measured symptoms and deployment profile. It includes scheduler/cpuset awareness, clock source, page faults, RSS, socket buffers and NIC timestamp capability without prescribing global host tuning. Sanitized examples are validated in release runbooks.

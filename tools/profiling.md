# Profiling tools plan

Provide build/profile presets and operator workflows for optional Tracy capture plus Linux `perf`, FlameGraph, BPF/bpftrace, `strace`, `numactl`, `taskset`, IRQ/cpuset inspection, page/cache-line/false-sharing analysis and `ethtool`. Tools collect build, hardware, affinity and workload metadata with each result. Evaluate LTO/PGO/post-link optimization, huge pages and optional kernel-bypass deployments only under `architecture/low-latency-live.md`, retaining correctness fingerprints and portable rollback.

Captures use explicit output paths, duration/size limits and redaction. Documentation distinguishes sampling, tracing and instrumentation overhead. Reference scenarios cover feed decode, book update, session dispatch, strategy callbacks, risk/OMS and research replay; results feed benchmark investigations, not semantic decisions.

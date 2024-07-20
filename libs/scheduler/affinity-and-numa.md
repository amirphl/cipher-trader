# Affinity and NUMA submodule plan

Discover CPU topology and plan optional pinning, NUMA-local memory and task-arena boundaries for low-latency/research profiles. The abstraction hides OS/oneTBB details and always supports an unpinned portable implementation.

Placement is configuration-driven with provenance and validates unavailable CPUs/nodes. Benchmarks must prove benefit under realistic load. Tests cover cpuset restrictions, fallback, oversubscription prevention and clean shutdown.

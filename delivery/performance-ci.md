# Performance-regression CI plan

Maintain versioned benchmark baselines by representative hardware class, compiler, deployment/durability profile and dataset. Pull requests run stable targeted suites; nightly/release runs cover event dispatch/watermarks, OMS/allocation/netting/execution algorithms, scenario risk, book reconstruction, indicators/features, journal, ingest/compaction, replay, frontend fan-out and local/distributed research.

Noise is characterized with warmup, repetitions and statistical comparison. A regression outside the benchmark-specific budget fails; waivers require owner, evidence, risk, expiry and new baseline justification. Correctness fingerprints and canonical/accelerated parity are checked before any speed comparison.

Artifacts include raw samples, summaries, environment/topology, dispatch path and flame/profile links. Improvements that rely on altered semantics, reduced quality checks or hidden data loss are rejected.

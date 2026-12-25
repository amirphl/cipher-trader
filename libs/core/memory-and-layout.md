# Memory and data-layout submodule plan

Define reusable allocation and layout policy: preallocated arenas, object pools, bounded ring buffers, small-buffer values, flat containers, reviewed Rust arena/pool crates, structure-of-arrays and hot/cold object splits. Ownership and lifetime remain explicit; pools cannot obscure domain identity or leak across sessions.

Tier 1 state uses contiguous/dense IDs and avoids allocation after warmup where measured. Research batches favor columnar buffers. mimalloc or jemalloc may be evaluated only against the system allocator with reproducible workloads and are adopted per profile only for material gains.

Tests include exhaustion, reset, alignment, exception safety and sanitizer runs. Benchmarks publish allocation counts, bytes, cache misses and latency; no layout optimization may change public semantics.

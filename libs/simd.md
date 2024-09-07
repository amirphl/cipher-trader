# `simd` library plan

## Responsibility

Provide a narrow `jesse::simd` abstraction, runtime CPU capability detection and scalar reference kernels. Domain libraries never include a vendor SIMD library directly.

## Policy

Prefer compiler autovectorization and contiguous data first. Evaluate reviewed Rust SIMD only for measured kernels and retain scalar, SSE4/AVX2/AVX-512 or NEON/SVE paths as supported. Dispatch is selected once per process/profile and recorded for diagnostics; unsupported paths fail back safely.

## Verification

Every vector kernel runs differential tests against scalar semantics, including tails, alignment, NaN and overflow. Benchmarks must demonstrate material gains on representative hardware. Optional SIMD dependencies and architecture flags remain per-target and may not change exact Tier 0 operations.

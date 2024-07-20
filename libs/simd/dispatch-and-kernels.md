# SIMD dispatch and kernel submodule plan

Own CPU feature probing, profile allowlists, function-table selection and common vector primitives used by indicators, statistics and replay transforms. No hot loop performs repeated capability detection.

Kernel contracts specify layout, alignment, aliasing, precision mode and scalar fallback. CI compiles each supported target, runs forced-path golden vectors and rejects illegal-instruction risk or tolerance drift. New kernels require a consumer benchmark and maintenance owner.

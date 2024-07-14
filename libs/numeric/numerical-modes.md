# Numerical execution-mode submodule plan

Define deterministic and performance floating-point modes under the normative numerical specification. Deterministic mode controls contraction/FMA, reduction order, NaN/missing rules, compiler options and RNG transforms; performance mode may use SIMD/FMA/approved approximations within declared error envelopes.

Modes apply per target/kernel rather than a global fast-math flag. Exact accounting/order values are excluded from approximate operations. Manifests record mode and CPU dispatch path. Cross-compiler scalar/SIMD golden vectors and adversarial NaN/overflow tests gate promotion.

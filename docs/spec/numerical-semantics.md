# Numerical semantics

Status: normative implementation contract, version 1. Exact accounting and analytical floating point are separate domains.

## Exact decimal representation

An authoritative decimal is represented by a signed integer coefficient and nonnegative base-10 scale. Public order, price, quantity, money, fee, rate, balance, collateral, and settlement types name their range and permitted increments. Canonical serialization preserves coefficient and scale losslessly; text decimal parsing rejects exponents or values outside declared schema limits unless explicitly supported.

Addition/subtraction align scales using checked widening. Multiplication and division use at least 128-bit intermediates for 64-bit domain values, with checked narrowing. EVM raw token quantities use checked 256-bit arithmetic inside the DEX boundary and explicit lossless conversion when entering common exact types; overflow is an error.

Scale conversion, increment rounding, and residue disposition are explicit operations. Venue/instrument rules specify legal tick/step/minimum and direction. The generic default for an otherwise unspecified exact division is round-half-even, but venue accounting and conservative risk policies override it by named rule. Rounding direction cannot depend on side without a declared policy.

Comparisons use exact common-scale arithmetic. Conversion from binary floating point is rejected at authoritative boundaries unless an explicit lossy conversion policy records direction and error. Residual dust from allocation/netting is posted to a named account or retained in a residual field; it never disappears.

## Overflow, signs, and missing values

Overflow, underflow of representation, invalid scale, negative unsigned quantity, division by zero, and impossible increment produce typed errors. Saturation is forbidden for authoritative amounts. Risk estimates may use wider/approximate values but cannot bypass exact order and ledger validation.

Missing and nonfinite analytical values are distinct: missing input, insufficient warmup, undefined result, positive/negative infinity, and NaN have schema-owned nullable/status representations. APIs never emit invalid bare JSON NaN/infinity. An indicator or statistic defines its accepted nonfinite inputs and propagation.

## Floating-point modes

Deterministic mode disables project-wide fast math, controls FMA/contraction, fixes reduction order and algorithm versions, defines NaN behavior, and uses frozen RNG transforms. It is required for parity, published reproducible research, CI reference vectors, and semantic fingerprints.

Performance mode may enable measured SIMD, FMA, approved approximations, or alternative reduction order per kernel. Each kernel documents absolute/relative/ULP error bounds over its valid domain and exact fields remain excluded. CPU dispatch cannot silently select a different semantic mode.

Scalar reference implementations remain available. Accelerated paths prove identical exact fields and tolerance-bounded analytical fields across compilers, architectures, batch sizes, and worker counts. Reduction partition boundaries and parallel scheduling are explicit where deterministic mode requires them.

## Addressable randomness

A draw is identified by root seed, experiment/trial/scenario identity, registered stream label, logical index, generator version, and distribution-transform version. Stable labels prevent unrelated model additions from perturbing existing streams. Worker count, scheduling, batch size, and cancellation of unrelated trials do not alter surviving results.

Distribution algorithms, rejection rules, cumulative-index checkpoints, and seed derivation have cross-language golden vectors. Cryptographic randomness uses an approved separate provider and never a simulation PRNG.

## Metrics, tolerances, and versions

Each analytical formula defines sampling cadence, annualization/calendar, population/sample choices, degrees of freedom, bias correction, interpolation, minimum samples, zero denominators, and stability method. Every tolerance is justified by error analysis or reference behavior and recorded with the test vector; a tolerance cannot be widened merely to accept drift.

Formula, rounding, generator, distribution, numerical-mode, and dispatch-policy identities enter reproducibility manifests and affected result schemas. A behavior outside the old tolerance is a versioned semantic change requiring an ADR and regenerated reviewed fixtures.

## Conformance

Tests use arbitrary-precision references for exact arithmetic, min/max/sign/scale boundaries, all rounding modes, monotonic rounding, allocation residuals, reservation conservation, and overflow fuzzing. Floating tests cover NaNs/infinities, constant/extreme/strided data, tails/alignment, forced CPU paths, reduction partitions, compilers, and worker counts. Every accelerated kernel has scalar differential vectors and a disable switch.

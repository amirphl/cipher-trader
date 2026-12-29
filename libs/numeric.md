# `numeric` library plan

## Responsibility

Provide shared numerical building blocks that do not belong to a technical indicator or financial domain: checked scaled-integer arithmetic support, decimal scaling/rounding helpers, descriptive statistics, regression, rank operations, DSP filters, numerical execution modes and narrow nalgebra/ndarray/statrs adapters. Addressable randomness belongs to `rng`, broad research validation to `statistics` and CPU dispatch to `simd`.

## Numeric policy

Authoritative accounting remains in domain types owned by core/accounting; this library supplies checked operations and large intermediates, including 128-bit multiplication and explicit overflow/rounding. EVM 256-bit quantities remain within DEX-specific boundaries unless a broadly justified type emerges.

Floating algorithms define input length, NaN/missing behavior, degrees of freedom, bias correction, numeric stability, and tolerance. Planned direct replacements include relative extrema, FIR filtering, skewness, kurtosis, median absolute deviation, Spearman/rank statistics, Gaussian KDE, and alpha/beta OLS. Statsmodels and SciPy are removed after golden parity.

## Dependencies

Use nalgebra for linear algebra, ndarray selectively for NumPy-like multidimensional operations, and statrs for distributions/special functions. Cipher Trader-owned slices and structure-of-arrays remain the hot-path data model. No pandas-like abstraction is introduced.

## Implementation and proof

Freeze Python/NumPy/SciPy/statsmodels vectors with edge cases; specify formulas and version-coupled behavior; implement scalar/batch kernels; add property, tolerance and cross-platform tests; benchmark representative lengths/strides/NaNs. Stochastic consumers obtain addressable streams from `rng`. Completion requires every migrated caller to name its numeric mode/contract and no hidden dependency on NumPy summation order or global fast-math flags.

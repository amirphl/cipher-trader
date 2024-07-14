# Statistics and DSP submodule plan

Replace narrow SciPy/statsmodels uses with documented Jesse kernels: relative extrema, FIR filtering, skewness, kurtosis, median absolute deviation, ranks/Spearman, Gaussian KDE, linear regression and alpha/beta. Define exact formulas, bias/degree-of-freedom choices, minimum samples, ties, NaNs, infinities, constant data, and numerical stability.

Eigen supplies QR/SVD where needed; Boost.Math supplies distributions/special functions. Implement a clear reference path first, then measured batch/streaming variants. Public inputs are spans/owned result records rather than xtensor types unless multidimensional semantics are essential.

Golden vectors come from pinned Python dependency versions and independent formula checks. Differential/property tests cover random and adversarial data, and tolerances are per algorithm. Completion requires all SciPy/statsmodels callers migrated and dependencies removed from native execution.

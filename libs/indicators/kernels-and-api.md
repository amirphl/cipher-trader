# Indicator kernels and API submodule plan

Group implementation by moving averages/smoothing, momentum/oscillators, trend/directional, volatility/bands/stops, volume/flow, statistics/regression, cycle/filter/DSP, transforms/candles, and composites. Shared numeric operations are named and owned once.

Public calls accept typed event/bar-series views or numeric spans, source selector, parameters, and scalar/sequential request. Named multi-output results remain coherent rather than partially typed fields. Streaming kernels target O(1) update state where possible; batch and streaming declare equivalence, lookback and invalidation rules under the normative numerical mode.

Use xtensor selectively, Eigen for regression/linear algebra, Boost.Math for distributions, and native SoA loops for hot kernels. Avoid allocating generic tensor/JSON objects per call. Register kernels as `libs/feature` nodes so common computations are deduplicated and cacheable. Benchmark short capped warmups, long research arrays, strided sources, streaming updates and composite graphs before SIMD/parallel work.

Tests cover lookback, empty/short/constant/NaN/infinite/extreme series, aliases/defaults, all candle sources, scalar versus last sequential value, and thread-isolated state.

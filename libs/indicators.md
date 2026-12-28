# `indicators` library plan

## Responsibility

Port the entire Jesse technical-indicator surface and Rust acceleration into Rust edition 2024 with documented batch and O(1)-where-possible streaming contracts, tick/bar source selection, numerical parity and registration into the shared `feature` graph/cache.

## API policy

Each indicator declares required lookback, parameters/defaults/ranges, accepted source shape, scalar versus sequential result, named multi-output fields, warmup/NaN behavior, precision expectations, and thread/state behavior. Jesse-owned spans and structure-of-arrays are primary inputs. ndarray is a numerical aid, not the public market-data model.

Indicators are grouped by moving average/smoothing, momentum/oscillator, trend/directional, volatility/bands/stops, volume/flow, statistics/regression, cycle/filter/DSP, price transforms/candles, and composite indicators. Shared kernels belong in `numeric` or a clearly named internal indicator component.

## Migration

Inventory all 174 Python indicator modules and all jesse-rust kernels. Freeze scalar and sequential vectors from the pinned baseline, including short inputs, NaNs, constant series, strided sources, extreme values, and named outputs. Port one family at a time; no indicator is complete without parity and benchmark evidence.

## Performance and correctness

Start with clear reference implementations. Add scalar-last, streaming, SIMD, or batch specializations only after benchmarks and differential proof. Cache invalidation must account for forming/mutated candles and research pipelines; unsafe carry-state caching is forbidden. Tolerances are per algorithm, with bit-exactness where the legacy contract requires it.

## Completion

The public catalog, documentation metadata, strategy facade, MCP discovery, tests, and Rust removal all use the same registry. Completion requires 100% catalog coverage, cross-platform numerical tests, and no runtime Rust dependency.

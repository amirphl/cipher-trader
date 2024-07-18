# Synthetic candle pipelines submodule plan

Define a batch/event transformation port with declared input window, output ownership, deterministic random stream, preserved fields, continuity, validity constraints, and whether observations are synthetic. Pipelines cannot mutate canonical source datasets.

Port baseline passthrough, Gaussian noise, Gaussian resampler, and moving-block bootstrap. Preserve timestamp and volume policy, positive prices, open/close continuity, true high/low bounds, batch rollover, seed behavior, and multivariate block dependence. Pipeline version/parameters become result metadata.

Tests compare fast/canonical simulator candles, check bounds/continuity/timestamps, deterministic seeds, independent instances, batch edges, sparse data, and input immutability. Any transformed candle feeds both strategy and execution models consistently.

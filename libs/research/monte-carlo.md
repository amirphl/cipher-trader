# Monte Carlo submodule plan

Support trade-order resampling and candle-path simulations as distinct methods with scenario identities, named random streams, input/model versions, resource limits, progress, cancellation, and confidence analysis.

Trade simulations reconstruct equity from resampled closed trades and compute metric distributions. Candle simulations apply selected deterministic-seed pipeline/model and run full engine sessions. Outputs include valid/failed scenario counts, percentiles/confidence intervals, original comparison, equity samples/references, diagnostics, and cautious interpretation.

Port Jesse trades/candles runners, zero-valid handling, logs/charts, resume/session hierarchy, and Ray workloads into worker processes. Tests cover seeded reproducibility, filtered failures, empty trades, confidence calculations, parallel order independence, cancel/resume/orphan states, and storage of large scenario output outside PostgreSQL blobs.

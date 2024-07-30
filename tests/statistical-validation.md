# Statistical-validation test plan

Validate bootstrap, Sharpe adjustments, multiple-testing methods and temporal split utilities against independent calculations, synthetic processes with known properties and deterministic reference vectors. Test coverage includes small/constant samples, heavy tails, autocorrelation, missing data and numerical extremes.

Leakage tests construct features/labels with lookback/outcome horizons and prove purging/embargo prevent forbidden overlap. Walk-forward folds remain reproducible across calendars and worker counts. Statistical tests use justified tolerances and avoid brittle assertions on random samples by relying on addressable fixed draws.

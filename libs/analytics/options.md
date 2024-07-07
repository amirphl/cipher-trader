# Option pricing and Greeks analytics submodule plan

Adapt Jesse instrument/marketdata records to QuantLib pricing engines, term structures, calendars where appropriate, dividends, and volatility surfaces. Return model outputs with model/engine/input/curve/surface versions, timestamp, convergence/error, and quality.

Support implied volatility and core Greeks first, with explicit European/American model selection and settlement conventions. Analytics use floating point and never replace exact order/accounting amounts. Portfolio aggregates outputs but owns positions.

Tests use independent analytic and QuantLib reference cases, put-call parity, finite-difference checks, deep ITM/OTM, near expiry, zero/negative-rate policy, missing/stale curves, non-convergence, American exercise, and cross-platform tolerances. Model changes are versioned for research reproducibility.

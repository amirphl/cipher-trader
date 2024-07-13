# `microstructure` library plan

## Responsibility

Own market-mechanism simulation semantics and fidelity selection for order-driven markets. It consumes normalized trades/books and produces modeled execution opportunities; simulation orchestrates it, while transaction cost and latency are separately composable models.

## Fidelity levels

Level 0 uses OHLC ambiguity policies; Level 1 uses trades; Level 2 uses depth; Level 3 estimates queue position; Level 4 reserves agent/impact models. A run declares its level and data sufficiency. Missing fidelity causes validation failure or an explicitly downgraded model, never fabricated precision.

## Verification

Calibrated scenarios test spread crossing, resting priority, partial fills, queue depletion, gaps and auctions. Model/version/calibration IDs enter every fill and manifest. Canonical and accelerated research paths share reference scenarios.

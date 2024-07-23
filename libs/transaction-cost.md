# `transaction_cost` library plan

## Responsibility

Own a composable transaction-cost calculation engine and itemized cost ledger. Accounting posts authoritative costs; simulation/live normalization invoke the same rules with actual or modeled inputs. `transaction-cost/analysis-and-feedback` separately calculates execution-quality benchmarks, adverse selection, opportunity cost and venue/algorithm scorecards for routing and calibration feedback.

## Components

Support commission, maker/taker tiers, spread, slippage, funding, borrow, FX rollover, exchange/clearing charges, option exercise/assignment, gas, MEV and failed-transaction costs. Every component records currency, exact amount, source/model, schedule version and causation.

## Verification

Golden schedules cover tier boundaries, currencies, rebates, negative fees, daily accrual and DEX failure. Sum of component ledger equals accounting postings and reported net performance. No analytics layer may reconstruct costs from price differences when ledger facts exist.

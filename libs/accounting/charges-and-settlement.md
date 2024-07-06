# Fees, funding, interest, rollover, and settlement submodule plan

Normalize charge schedules and facts while retaining maker/taker tier, currency, minimum, rebate, source, and exact rounding. Funding and interest specify rate, notional base, accrual interval, effective time, and settlement currency. FX rollover includes value date, long/short swap, holiday and triple-swap rules.

Settlement workflows cover spot delivery, futures cash/physical settlement, option premium/exercise/assignment, and DEX token/gas movements. Pending versus final settlement and chain reorg reversal are explicit states.

Tests use venue examples and edge dates, partial fills, multiple fee currencies, negative rebates/rates, funding at position changes, FX holidays, option expiry, transaction revert/reorg, and idempotent corrections. Analytics consumes normalized postings rather than recomputing fees.

# Double-entry ledger submodule plan

Define chart of accounts, immutable balanced transactions/postings, exact asset/currency quantities, dimensions, event linkage, effective/recorded time, reversals, and rebuildable balance indexes. Ledger sequence and journal correlation support audit/recovery.

Posting templates cover cash/inventory exchange, realized PnL, fees/rebates, funding, interest, premiums, collateral transfers, margin reservations, settlement, exercise/assignment, token swaps, and gas. Templates are versioned and tested; adapters never post directly.

Migration freezes representative Jesse wallet/fee/PnL outputs, then expresses them as postings. Property tests prove balance, idempotency, reversal, replay, exact scale, and no mutation of past entries. Completion requires portfolio and reports to derive authoritative balances only from the ledger.

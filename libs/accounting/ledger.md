# Double-entry ledger submodule plan

Define chart of accounts, immutable balanced transactions/postings, exact asset/currency quantities, dimensions, event linkage, effective/recorded time, reversals, and rebuildable balance indexes. Ledger sequence and journal correlation support audit/recovery.

Posting templates cover cash/inventory exchange, realized PnL, fees/rebates, funding, interest, premiums, collateral transfers, margin reservations, settlement, exercise/assignment, token swaps, and gas. Templates are versioned and tested; adapters never post directly.

Migration freezes representative Jesse wallet/fee/PnL outputs, then expresses them as postings. Property tests prove balance, idempotency, reversal, replay, exact scale, and no mutation of past entries. Completion requires portfolio and reports to derive authoritative balances only from the ledger.

## Implemented v1 posting templates

One native posting names an owner, an account kind and an asset. Negative amounts decrease that account's balance. Available, Held, Collateral and Settled balances must stay nonnegative. Every successful transaction has zero net change per asset.

| Transaction | Source | Destination | Native amount |
| --- | --- | --- | --- |
| Deposit | External | Available | Positive deposit |
| Withdrawal | Available | External | Positive withdrawal |
| Spot | Seller Available, buyer Available | Buyer Available, seller Available | Base quantity and quote consideration |
| SpotWithFee | Spot legs and participant's Available | Spot legs and recipient's Fees | Fill legs and signed fee in its own asset. A negative fee credits the participant from Fees. Use Spot for zero fee |
| Fee | Available | Fees | Positive charge |
| Rebate | Fees | Available | Positive refund |
| Funding or interest | Available or the matching Funding or Interest account | Opposite side of the same pair | Absolute settled amount in payment asset |
| Realized PnL or variation margin | Available or RealizedPnl | Opposite side of the pair | Absolute cash-settled PnL |
| Collateral | Available or Collateral | Opposite side of the pair | Positive collateral movement |
| Settlement | Available, Settled or External | A different account kind among Available, Settled and External | Positive settlement or delivery |
| Reserve | Owner Available | Owner Held | Positive reservation |
| Release | Owner Held | Owner Available | Full remaining reservation |
| Capture | Owner Held | Specified destination | Up to remaining reservation. Use owner's Available for partial release |
| Reverse | Destinations of original postings | Sources of original postings | Exact original amounts and assets |

Transaction IDs identify immutable events, including the complete transaction metadata and its optional correlation, catalog and model versions. An identical retry returns the original sequence. Conflicting reuse fails. Reservation IDs remain allocated after release, capture or reversal. Reversing an earlier reservation operation requires reversing its dependent operations first. The ledger checks every resulting balance before appending the journal entry. Historical catalog resolution and instrument-scale validation belong to the caller before submitting native postings.

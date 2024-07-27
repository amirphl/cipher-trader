# QuickFIX broker adapter plan

Map selected counterparty FIX dictionaries and application messages to marketdata/execution/accounting facts while `libs/transport/fix` owns session transport. Counterparty-specific message versions, custom tags, sessions, CompIDs, sequence reset, and reject codes are frozen and tested.

Cover security definition/catalog, market-data snapshot/incremental/quote, new/cancel-replace/cancel orders, execution reports, business/session rejects, positions, balances/collateral where available, commissions/swaps, and mass status/reconciliation. Correlation between ClOrdID/OrigClOrdID/OrderID/ExecID is exact and idempotent.

Tests use a counterparty simulator plus captured sanitized messages for resend/PossDup, out-of-order/duplicate executions, cancel-fill races, partial fills, rejects, disconnect/logon, sequence persistence, and reconciliation. Production certification is counterparty-specific, not granted to the generic adapter.

# Advanced strategy API submodule plan

Define typed callbacks for start/stop, bars, trades, quotes, books, fills/order updates, timers, market sessions, funding, instrument lifecycle, option events, and chain events. Strategies receive a controlled context and return or submit typed targets/intents through services. Target-portfolio requests pass through `portfolio_construction`; direct executable intents still pass allocation/netting before account-level risk.

Callback ordering, reentrancy, exception, latency budget, subscription eligibility, and state persistence rules are explicit. Context views are valid only for the callback boundary unless copied. Strategies cannot mutate portfolio/orders/ledger or access network/database clients.

Test a minimal strategy across backtest/paper/shadow/live compositions, multi-instrument equal-time inputs, timers, fills, failures, and restart state. Usability examples belong in later user documentation; this phase specifies contracts only.

# Books, trades, and quotes submodule plan

Own live bounded state for trades, quotes/tickers, and order books. Books apply a validated snapshot then contiguous deltas, preserve venue sequence, enforce side/price ordering and depth policy, and transition to stale/recovery on gaps. Best bid/ask and derived spread are explicit quality-bearing views.

Trade aggregation preserves aggressor/side semantics when available and declares deduplication keys. Quotes distinguish firm/indicative/crossed/locked states. Ticker summaries are derived or source-labeled and never overwrite primary facts.

Migrate Jesse TradesState, TickersState, OrderbookState and models without database coupling. Tests cover insertion/removal, duplicate levels, truncation, zero quantity, crossed books, snapshots during reconnect, gaps, late deltas, bounded retention, and concurrent adapter publication into one session writer.

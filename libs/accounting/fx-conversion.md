# Currency conversion and reporting submodule plan

Maintain timestamped conversion edges sourced from tradable FX/crypto pairs, reference rates, or configured fallbacks. Each edge carries bid/ask/mid policy, source, freshness, and quality. Path selection is deterministic and records the chosen path.

Distinguish transaction, settlement, account, collateral, and reporting currencies. Realized PnL is posted in its native settlement currency and translated for reporting without rewriting original entries. Missing conversion produces explicit unavailable reporting fields and risk policy activation.

Tests cover direct/inverse/triangular paths, spread direction, stale edges, cycles, disconnected currencies, equal-cost ties, historical rates, and portfolio base-currency changes. This removes Jesse's same-quote route constraint before the FX pilot.

### IP-03 reporting policy

`FxGraph::snapshot` pins a catalog version, a Unix-nanosecond boundary, and each asset's settlement scale. Per source and directed pair, the latest observed quote known by that boundary supersedes older observations. Its inclusive age limit determines availability. The graph selects the fewest fallback legs, then the fewest total legs, then the lexicographically smallest sequence of immutable quote IDs. A quote and its inverse share the observation ID.

Executable valuation sells a positive base balance at bid and buys base with a positive quote balance at ask. A liability uses the opposite side to cover the debt. Mid valuation uses the supplied mid observation. Each leg rounds once at the receiving asset's scale with the caller's rounding mode. The result carries the chosen path, catalog version and as-of boundary. A missing path returns an error.

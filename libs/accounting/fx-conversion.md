# Currency conversion and reporting submodule plan

Maintain timestamped conversion edges sourced from tradable FX/crypto pairs, reference rates, or configured fallbacks. Each edge carries bid/ask/mid policy, source, freshness, and quality. Path selection is deterministic and records the chosen path.

Distinguish transaction, settlement, account, collateral, and reporting currencies. Realized PnL is posted in its native settlement currency and translated for reporting without rewriting original entries. Missing conversion produces explicit unavailable reporting fields and risk policy activation.

Tests cover direct/inverse/triangular paths, spread direction, stale edges, cycles, disconnected currencies, equal-cost ties, historical rates, and portfolio base-currency changes. This removes Jesse's same-quote route constraint before the FX pilot.

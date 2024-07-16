# Portfolio valuation and exposure submodule plan

Aggregate cash, inventory, positions, reservations, collateral, and unrealized values by account, strategy, venue, asset, instrument, and reporting currency. Price policy selects mark/index/mid/last/model with timestamp and quality.

A currency conversion graph finds valid paths, prevents cycles/stale edges, and reports unavailable/partial values. Portfolio value never assumes shared quote currency. Exposure views include gross/net notional, leverage, concentration, base/quote currency, underlying, sector, venue, and liquidity where metadata exists.

Tests cover missing/stale marks and FX paths, multiple accounts/currencies, open-order reservations, spot inventory, perpetual multipliers, cross/isolated collateral, and deterministic daily/equity snapshots. Port Jesse portfolio-value and daily-balance behavior with documented improvements.

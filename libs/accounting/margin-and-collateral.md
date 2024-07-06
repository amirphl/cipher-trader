# Margin, collateral, and reservations submodule plan

Own exact balance reservations and accounting representations for available, held, collateral, borrowed, accrued, and settled amounts. Margin policies consume positions/orders/venue rules but post through ledger templates.

Support spot reservation, cash/margin borrowing, cross and isolated derivatives margin, initial/maintenance requirements, leverage caps, variation margin, liquidation fees, and multi-collateral haircuts/conversion. Venue-specific formulas are versioned policy implementations, not branches in a generic exchange class.

Port Jesse SpotExchange/FuturesExchange available-margin, leverage, insufficient-margin, cancellation release, and liquidation accounting. Tests prove no double spend/release, exact rounding, cross-account isolation, oversize reduce-only behavior, replay, and failure-safe reservation rollback.

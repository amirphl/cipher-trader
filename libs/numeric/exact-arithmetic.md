# Exact arithmetic submodule plan

Provide checked scale conversion, add/subtract/multiply/divide, wider intermediates, rounding modes, comparison, and overflow diagnostics used by Price, Quantity, Money, Rate, Lots, Ticks, and balances. Domain types remain owned by core/instruments/accounting; this submodule supplies audited mechanisms.

Every venue/instrument defines input scale, legal increments, minimums, and rounding direction. Conversion from textual decimal is exact; binary floating input is rejected at authoritative boundaries or accepted only through an explicit lossy conversion policy. Aggregation avoids scale drift and records residual handling.

Property tests compare against arbitrary-precision references, exercise min/max/zero/sign/scale boundaries, and prove rounding monotonicity and reservation conservation. Fuzz textual parsing and overflow paths. Benchmark without weakening checks. EVM 256-bit values remain in the DEX adapter until a cross-domain requirement is demonstrated.

# Binance adapter plan

Cover Binance global spot, US spot, perpetual futures, and futures testnet as explicit product/listing variants sharing only proven protocol components. Preserve historical candle import, symbols/timeframes, page limits, normalization, and errors before live certification.

Specify REST/WS endpoints, authentication/time sync, listen/account stream lifecycle, book snapshot/delta sequence, trades/bars/marks/funding, precision filters, rate-limit weights, client-order IDs, position/margin modes, order capabilities, and regional/testnet differences from official specifications frozen at implementation time.

Tests use captured payloads plus sandbox/testnet for pagination, sequence gaps, reconnect, timestamp drift, 429/bans, exact rounding, partial fills, cancel races, reduce-only, funding, balances/positions, idempotent retry, and full reconciliation. Capabilities differ by product rather than venue-name branches.

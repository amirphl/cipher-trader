# Gate adapter plan

Cover Gate spot and USDT perpetual historical data, keeping main/product components explicit. Preserve current driver page sizes, timeframe and symbol mapping, pagination, normalization, and error behavior.

Live discovery documents REST/WS versions, channel sequence/checksum, authentication, rate limits, contract multipliers, settlement, precision, client IDs, order/TIF/reduce-only capabilities, position/margin modes, funding, balances, and reconciliation. Product-specific fields become instrument/account metadata.

Tests cover both product catalogs and candles, page/range edges, gaps/duplicates, malformed responses, throttling, exact contract quantities, book recovery, fills/cancels, funding, and reconnect reconciliation. Testnet availability and limitations are recorded before certification.

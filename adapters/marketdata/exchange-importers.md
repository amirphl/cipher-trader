# Exchange historical importer plan

Provide historical candle sub-adapters for Apex, Binance, Bitfinex, Bybit, Coinbase, Gate, Hyperliquid, Kraken, KuCoin, and Lighter. Reuse venue transport/auth/catalog utilities only through stable internal adapter components; historical import remains independently deployable from live execution.

For each product variant freeze supported symbols/timeframes, maximum page size, interval semantics, timestamp units, inclusive/exclusive range, response order, zero-volume/missing-bar behavior, error mapping, rate-limit weights, and backup-source policy. Normalize into the shared half-open batch contract and quality flags.

Port current driver contract tests, including futures page limits, Bybit symbol errors, Apex malformed/unsupported responses, KuCoin bounded rate limiting, resume without duplicate fetch, backup exact ranges, cancellation, and bounded synthetic tails. Certification matrix tracks each venue/product separately.

# Coinbase adapter plan

Preserve Coinbase spot historical candle and symbol-catalog behavior first. Model product IDs and asset pairs through the instrument catalog, not string splitting. Specify granularity, inclusive/exclusive ranges, page limits, missing bars, errors, and rate limits.

Any live adapter discovery must select and freeze the intended Coinbase API family, authentication scheme, market-data sequence/recovery, order/client-ID semantics, portfolios/accounts, fee currency, and reconciliation endpoints. API-family ambiguity must be resolved by ADR before implementation.

Tests cover catalog aliases, range edges, response order, sparse intervals, malformed/error/rate-limit behavior, and exact normalization. Live certification adds authenticated signature vectors, book recovery, lifecycle/reconciliation, regional/product capability gating, and sandbox/controlled pilot.

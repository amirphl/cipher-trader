# Bitfinex adapter plan

First preserve Bitfinex spot historical import: catalog/symbol aliases, supported intervals, pagination direction/range, candle normalization, empty/error behavior, and rate limits. Treat historical support as separate from any future authenticated/live adapter.

Live discovery, if selected, must document channel subscription IDs, sequence/checksum behavior, book modes, authentication, order flags/types, client IDs, wallet/account distinctions, fee currency, and reconciliation endpoints. Do not force venue-specific wallet semantics into accounting.

Contract tests cover symbol conversion, timestamp/range boundaries, descending/ascending data, duplicates/gaps, malformed/error responses, and throttling. Live certification adds snapshot/delta checksum recovery, order/fill/account flows, ambiguous submissions, disconnect reconciliation, and soak.

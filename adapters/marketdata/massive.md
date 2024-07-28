# Massive data-provider adapter plan

Cover Massive stocks, currencies, indices, and futures as explicit asset/instrument provider variants over a shared aggregates/catalog client. Preserve current typed historical contracts, credentials validation, symbol normalization, pagination, retry/rate-limit coordination, and futures product/contract discovery.

Document adjustment modes, market identifiers, currency/timezone/VWAP/transaction-count fields, aggregate range semantics, next URL validation, product expiry metadata, provider status/error mapping, and source provenance. Credentials come through auth references and cache keys never include secrets.

Tests port current contract/catalog/credential cases and add cross-asset range boundaries, invalid next URLs, malformed types, rate-limit shared state, retry-after, missing metadata, futures chains, duplicate/gap quality, and deterministic dataset manifests.

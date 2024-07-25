# Apex adapter plan

Cover Apex Omni perpetual catalog and historical candles for mainnet/testnet, then evaluate live market/account/execution support as a separate certification. Replace bundled/generated Python zkLink SDK blobs with an audited native protocol/signing boundary or maintained external component; do not translate generated source.

Discovery must document product/symbol mapping, timestamps/timeframes, pagination, missing data, request signing, chain/domain identifiers, rate limits, numeric precision, error payloads, and testnet differences. Credentials/signing use auth ports and never leak into parser code.

Tests replay captured valid/error/malformed responses, unsupported payloads, pagination boundaries, normalization/quality, precision, signature vectors, and retry limits. Live promotion additionally requires order/account reconciliation, nonce/idempotency behavior, disconnect recovery, and testnet soak.

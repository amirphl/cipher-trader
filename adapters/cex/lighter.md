# Lighter adapter plan

Preserve Lighter perpetual mainnet/testnet historical import while isolating protocol-specific signing/account state. Replace any architecture-specific Python signer artifact with an audited native library/service selected through security review.

Discovery documents market IDs/symbols, timestamps/intervals/pagination, precision, API/WS sequence, authentication/signing domain, nonce/order IDs, rate limits, order capabilities, funding/marks, account state, and reconciliation. Testnet and mainnet differences are explicit capabilities.

Tests cover importer normalization, malformed/unsupported responses, exact signature/nonce vectors, rate limits, disconnect/replay, partial fills/cancel races, balances/positions, and reconciliation. Live enablement requires signer isolation and protocol threat model approval.

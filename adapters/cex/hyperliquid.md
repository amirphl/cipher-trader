# Hyperliquid adapter plan

Preserve Hyperliquid perpetual mainnet/testnet historical import, then model its live mechanism and signing requirements without pretending protocol-specific state is a generic exchange object. Catalog maps assets/contracts, decimals, multipliers, marks/funding, and availability.

Discovery documents info/exchange endpoints, WebSocket subscription and sequence semantics, signature/domain rules, nonce behavior, rate limits, client IDs if supported, order types/flags, account clearing state, fees, fills, and reconciliation. Signing uses an auth signer port.

Tests include historical pagination/normalization, malformed/error payloads, precision, signature/nonce vectors, reconnect, duplicate fills, cancel races, funding/account updates, and testnet reconciliation. Live promotion requires explicit risk review of protocol custody/signing assumptions.

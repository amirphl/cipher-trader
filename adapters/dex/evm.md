# EVM subsystem plan

Define chain/network identity, JSON-RPC client, typed block/log/receipt/call data, head tracking, confirmation/finality policy, reorg detection, fee estimation, nonce coordinator, transaction builder/serializer, broadcast/replacement tracker, and signer requests.

RPC providers are untrusted and may disagree. Quorum/cross-check policy is configurable for critical reads. Nonces are reserved durably per signer/chain and reconciled with pending/latest state. Transaction identity and lifecycle survive restart; reorgs emit reversal/reapplication facts.

Use simdjson for responses, checked 256-bit quantities, approved Keccak/secp256k1/Wallet Core components, and auth signer ports. Fuzz RPC and ABI inputs. Tests cover wrong chain, malformed values, provider lag/disagreement, nonce races, EIP-1559 fees, replacement, dropped tx, revert, receipt/log mismatch, and deep reorg.

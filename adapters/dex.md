# Decentralized exchange adapter family plan

## Scope

Provide blockchain and protocol adapters for quotes/routes, swap intents, unsigned transaction construction, signing requests, broadcast, pending/replacement/mined/reverted/finalized lifecycle, gas/nonce management, chain state, and reorgs.

## Architecture

EVM RPC, signer, nonce, gas, transaction pool, chain state, and reorg components are separate. Protocol adapters such as constant-product, concentrated-liquidity, Curve-like pools, and aggregators consume these services. Execution is not forced into an order model.

## Security

Private keys stay behind signer ports. Validate chain ID, contract/address allowlists, calldata intent, token metadata/decimals, allowance/permit, slippage, deadline, gas bounds, simulation result, and recipient before signing. Optional private relays are capabilities. Never implement cryptographic primitives.

## Pilot

Start with one EVM chain and one protocol after CEX domains mature. Require fork/local-chain tests, testnet where meaningful, independent quote/math vectors, transaction/reorg recovery, signer threat model, shadow mode, and strict capital limits.

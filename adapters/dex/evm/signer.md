# EVM signer integration submodule plan

Translate a validated unsigned transaction or typed-data request into the generic auth signer port and verify the returned public identity, chain/domain, signature, and encoded transaction. This submodule never stores or receives a private key.

Before signing, policy validates chain ID, nonce, fee/gas limits, recipient, value, calldata-decoded action, token/spender/contract allowlists, slippage/deadline, approval size, and simulation result. Human-readable intent and digest are audit-linked.

Use approved secp256k1/Wallet Core/OpenSSL components only within selected signer implementations. Tests cover known vectors, wrong signer/chain/domain, malleability/replay protections, altered calldata, policy denial, hardware/remote timeout, rotation, redaction, and signature verification before broadcast.

# Secrets, credentials, and signers submodule plan

Define secret references, provider lookup, short-lived guarded secret values, adapter credential schemas, rotation, and signer requests/responses. Providers include restricted local development, environment override, OS keychain/secret service, Vault/KMS/HSM, hardware wallet, and remote signer.

Exchange credentials should default to trading enabled only where needed, withdrawals disabled, IP restrictions and subaccounts encouraged. DEX adapters construct unsigned transactions and request signatures; they never receive private keys. Use OpenSSL/libsodium/libsecp256k1/Trust Wallet Core only for their approved roles.

Tests cover provider outage, wrong scope, rotation during reconnect, redaction/copy prevention, logs/dumps, signer policy rejection, signature verification, chain/domain replay, and plugin permission. Audit records include reference identity and action, never secret material.

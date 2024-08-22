# `auth` library plan

## Responsibility

Define secret references/providers, exchange and data-provider credential metadata, DEX signer ports, control-plane identities, authentication/session/token services, role/permission evaluation, and redaction-safe audit data.

## Secret model

Secrets use the redaction-safe value contract from `security` and are obtained just in time from environment-backed development stores, OS keychains, Vault/KMS/HSM or remote signers. Configuration and PostgreSQL store references/encrypted payloads, never general plaintext fields. Raw access is explicit, scoped, time-bounded where possible and audited.

## Credentials and signing

Credential schemas are adapter-declared and versioned; they cover API key/secret/passphrase/subaccount and provider keys without exposing values to dashboard queries. Signer requests contain chain/domain, payload digest, policy context, and human-readable intent where possible. Implementations include local-development, OS, Vault, HSM, hardware, and remote signers; adapters see only signatures/public identity.

## Control plane

Support local password/token migration, secure password hashing, short-lived access/session tokens, rotation/revocation, RBAC, optional mTLS/service identity, and authorization on REST, WS, downloads, and destructive operations. JWT uses jsonwebtoken plus rustls only where stateless tokens are appropriate.

## Verification

Threat-model credential import/export, token theft, logs/crash dumps, plugin access, path traversal, replay, CSRF, brute force, signer substitution, and compromised sidecars. Tests prove redaction, expiry/revocation, least privilege, withdrawal-disabled guidance, and denial by default.

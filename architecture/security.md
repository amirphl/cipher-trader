# Security architecture plan

## Trust boundaries

Treat user strategies/plugins, dashboard clients, venue/provider endpoints, imported files, alternative-data text/payloads, database contents, journals/snapshots, Python sidecars, model/routing/calibration artifacts and DEX RPC responses as separate trust boundaries. Live signing and exchange credentials receive the strongest isolation. External text is untrusted data and cannot issue instructions to tools, models or strategies.

## Secrets and signing

Domain and adapter APIs use opaque credential and signer handles. Private keys never enter venue adapter logic, configuration DTOs, logs, crash dumps, or general environment dumps. Development may use a restricted local secret store; desktop uses OS keychain/secret service; production supports Vault/KMS/HSM/remote signers. DEX transaction signing is separated from construction and broadcast.

## Control-plane security

Default binding is localhost. Remote operation requires TLS, authentication, rate limits, request-size limits, secure cookies or bearer-token handling, CSRF policy where relevant, audit logging, and role-based authorization. Optional mTLS protects service-to-service control. Download/export endpoints and WebSockets use the same authorization model as REST.

## Plugin and strategy security

Plugin manifests declare permissions and capabilities. ABI validation checks independent contract version and structure sizes before any callback. Production policy can require signature verification against trusted/non-revoked signers before loading; unsigned development use is explicit. Model, routing, calibration and scenario artifacts follow equivalent signed provenance, approval, activation and rollback policy through `model_governance` or their owning module. Third-party strategy execution is not assumed safe merely because it is Rust; untrusted strategies run in constrained workers. Live strategy plugins require provenance and operator enablement.

## Input and supply-chain security

All parsers enforce size, depth, count, numeric, timestamp and UTF-8 constraints before normalization. Imported CSV/Parquet paths are rooted and canonicalized. A secret-safe value type redacts formatting/serialization by default and requires explicit raw access. Dependency versions are locked, licenses/vulnerabilities scanned, artifacts/provenance signed and an SBOM published. Cryptographic primitives come only from approved libraries in `third-party.md`.

## Verification

ASan, TSan, and Miri, static analysis, compiler hardening, and cargo-fuzz/libFuzzer are release inputs. Fuzz targets include JSON, WebSocket, FIX, event/journal, snapshot, CSV, symbol catalogs, and DEX RPC/transaction parsing. Threat models and secret-redaction tests gate every new adapter and credential type.

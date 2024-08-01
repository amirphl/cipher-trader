# Release engineering plan

Produce versioned `jesse`, `traderd`, `researchd`, and `apid` binaries/packages for Linux x86_64/ARM64 and macOS ARM64, plus macOS x86_64 while required. Sidecars ship separately with locked Python environments. Docker/systemd packaging is optional for production and not required for native development.

Use semantic product/API/plugin ABI/schema versions with a compatibility matrix. Release artifacts are reproducible where feasible, signed, checksummed, accompanied by SBOM/licenses/provenance, migration notes, configuration diff, known issues, and rollback instructions. Plugin SDK and host versions are released coherently.

Promotion stages are internal fixtures, research parity, captured venue payloads, public/private read-only feeds, paper, shadow, venue sandbox/testnet/demo, limited live canary, then broader availability. Model, execution-algorithm, routing, config and plugin changes use the same evidence path with approved rollback. Rollback preserves journal/schema compatibility, writer fencing and reconciliation. No release proceeds with unresolved order/accounting parity, failed recovery/backup restore, unmet RTO/RPO, critical CVE, unsigned artifact, or undocumented migration.

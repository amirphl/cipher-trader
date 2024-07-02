# High availability, disaster recovery, and operational safety plan

## Availability posture

Trading sessions use single-active ownership. Availability automation must preserve order idempotency, account truth, and risk safety. The control plane can scale independently without changing trading ownership.

## Fencing and standby

A standby becomes active only after an externally enforced fencing epoch proves the prior writer cannot transmit. The fencing authority, lease storage, epoch validation, adapter enforcement, and split-brain behavior are versioned deployment contracts. A process believing it is active is insufficient evidence.

Failover loads a compatible snapshot/journal, establishes the new epoch, reconciles every venue/account/chain state, applies safe discrepancy policy, and only then enables exposure-increasing commands. Venue-native cancel-on-disconnect/dead-man capabilities are used where reviewed, with explicit behavior when unsupported. An independent supervisor retains stop/cancel capability during strategy or session failure.

## Redundancy

Deployment profiles define redundant market/account feeds, execution gateways, journal storage, clock sources, and network paths. Health compares sources and records divergence; failover never picks a venue/account state merely because it is newer when sequence/cursor consistency is unresolved.

Research and control-plane services use leases and idempotent outcomes. Their failover cannot produce duplicate trading commands or mutate worker results incompatibly.

## Backup and disaster recovery

Backups cover journals/snapshots, schema registries, reference/dataset catalogs, configuration and provenance, strategy/plugin/model artifacts, experiment/job state, audit records, encryption/key metadata, and required legacy migration records. Secret backups use the owning secret provider's protected recovery process.

Each service publishes recovery-time objective (RTO), recovery-point objective (RPO), maximum permissible unresolved-order window, retention, backup frequency, integrity-check schedule, and restore dependencies. Objectives distinguish host loss, storage loss, site loss, and control-plane-only loss. Trading RPO cannot exceed the explicit low-latency durability gap policy.

Restore drills use isolated environments and real compatibility checks. A backup is valid only after checksum, schema, artifact, journal-chain, decryption, replay, and reconciliation tests pass. Site recovery includes network/endpoint/certificate/DNS/secrets runbooks and capital-safe reactivation stages.

## Operational controls

Runbooks cover feed/account stale, ambiguous submission, reconciliation mismatch, disk/journal failure, clock fault, strategy/plugin crash, runaway worker, credential rotation/revocation, malicious input, kill/flatten failure, failover, site loss, and rollback. Alerts map to actionable severity, owner, escalation, and evidence bundle.

Software/config/plugin/model rollout uses staged research, paper, shadow, testnet/demo, limited live canary, then broader promotion. Rollback verifies journal/schema compatibility and reconciles open exposure before switching writers. Destructive operations require authorization, expected version, audit, and dry-run where applicable.

## Verification

Chaos tests kill active/standby/coordinator processes at every send and durability boundary, expire/fence leases, partition networks, disagree venue sources, lose disks/sites, restore stale/corrupt backups, rotate keys, and repeat recovery. Acceptance requires no two unfenced transmitters, no duplicate logical order/posting, explicit unresolved exposure, and measured RTO/RPO within the approved profile.

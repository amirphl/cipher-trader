# Distributed research and data-locality submodule plan

## Scope

Extend local worker scheduling to remote compute only through the existing versioned worker/artifact contracts. Local-process and remote execution produce identical exact results under the same manifest.

## Scheduling

Workers advertise architecture/CPU dispatch, memory, disk/cache, network, optional GPU, supported schemas/models, and trust zone. Jobs declare immutable input/artifact hashes, resource needs, locality preferences, security constraints, deadlines, and deterministic numerical mode. The scheduler weighs data locality, transfer cost, cache warmth, fairness, quotas, and failure history without allowing these choices to change results.

Shared artifact caches are content-addressed, bounded, checksummed, and authorized. Cache misses fetch from approved storage; incomplete or corrupt entries are quarantined. Large bulk data uses Arrow IPC/Parquet or direct dataset reads rather than control-message blobs.

## Leases and failure recovery

Leases, heartbeats, checkpoints, output commit, and terminal results are idempotent. Coordinator/worker/network loss can retry a deterministic unit without double-publishing artifacts. Orphan outputs are adopted only after checksum/manifest and lease validation. Autoscaling and preemptible capacity are deployment options with explicit retry budget and checkpoint policy.

## Verification

Run identical manifests across local/remote, architectures, cache states, worker counts, and failure schedules. Test slow/duplicate transfers, stale cache, artifact poisoning, cross-tenant authorization, lease split-brain, worker preemption, and coordinator loss. Record topology and transfer costs while requiring unchanged semantic fingerprints.

# Research worker protocol compatibility plan

The dedicated `libs/worker` library owns versioned commands, progress, heartbeat, result, failure, cancellation and checkpoint schemas between `researchd` and isolated workers. This document preserves research orchestration requirements while consumers migrate to that owner. Requests reference immutable data/artifacts by checksum and contain resource limits and a reproducibility manifest.

Workers perform no coordinator database mutation; they emit idempotent outcomes. The coordinator persists state before launch, leases work, detects orphaned processes, reconciles terminal files/messages, and distinguishes validation, strategy, engine, resource, cancellation, and infrastructure failure.

MessagePack is suitable for control messages; Parquet/files carry large outputs. Tests cover version mismatch, truncated/duplicate messages, crash at each lifecycle boundary, lost heartbeat, forced cancellation, output checksum, resource limit, and safe cleanup. One worker failure cannot terminate unrelated trials.

# Strategy state, snapshot and reload submodule plan

Define typed, versioned strategy-state snapshots for restart, migration and recovery. The SDK exposes state writer/reader abstractions without storage or serializer dependencies; strategies declare snapshot schema, compatibility and consistency boundary.

V1 targets stop/snapshot/restart/restore. Future hot reload requires ABI validation, quiescing at an event boundary, old-state capture, new-plugin verification, explicit state migration, restore and rollback. Unsafe or incompatible reload fails without disturbing the current strategy.

Fixtures test partial/corrupt snapshots, schema upgrades, deterministic continuation and rollback. Hot reload remains P2 and cannot bypass plugin trust, quotas or reconciliation.

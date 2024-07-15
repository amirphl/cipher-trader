# OMS idempotency submodule plan

Define idempotency keys for outbound commands and dedup keys for inbound acknowledgements, fills, cancels and corrections. Scope and retention follow venue/session rules; hashes never replace authoritative external IDs when those exist.

The store atomically couples accepted event identity with the resulting state transition/accounting emission. Snapshot/restore preserves the dedup horizon. Tests cover reconnect replay, same ID/different payload conflict, out-of-order duplicates and bounded compaction.

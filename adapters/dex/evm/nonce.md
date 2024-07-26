# EVM nonce coordinator submodule plan

Own durable per-chain/per-signer nonce observation, reservation, transaction association, release/reuse policy, replacement, cancellation, restart recovery, and reconciliation with pending/latest RPC state. Multiple sessions cannot independently allocate from one signer without this coordinator.

Reservations are exact, idempotent, and journal-linked. Ambiguous broadcast keeps a nonce occupied until transaction lookup/reconciliation proves outcome. Dropped/replaced transactions and externally submitted nonces are explicit discrepancies requiring deterministic or operator policy.

Tests cover concurrent requests, gaps, external wallet use, RPC disagreement, crash before/after reserve/sign/broadcast, underpriced replacement, dropped pool entry, deep reorg, repeated recovery, and no duplicate nonce assignment.

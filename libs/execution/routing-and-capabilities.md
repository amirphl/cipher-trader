# Execution routing and capability submodule plan

Match intents to account, venue listing, execution mechanism, and adapter based on strategy/allocation scope, static capabilities, dynamic health, fees/liquidity, approved TCA/calibration artifacts and configured policy. Routing never branches on hard-coded venue names.

Capabilities include parameterized order types, TIF, post/reduce-only, amend/cancel, OCO/brackets, batch, client IDs, precision, position/margin modes, RFQ, swap exact-input/output, permit, private relay, and finality. Required capabilities are validated before strategy start and again when dynamic health changes.

Initial routing is deterministic configured selection; `execution/algorithms` owns calibrated smart/multi-venue routing as a versioned policy with auditable approved artifacts. Tests cover unsupported flags, fallback prohibition/permission, health changes, precision, account authorization, deterministic ties, stale/artifact changes and no accidental downgrade of protective semantics.

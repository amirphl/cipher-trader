# Independent kill-switch submodule plan

Run a minimal supervised safety path independent of strategy callbacks and, where deployed, independent of the main session worker. Triggers include manual, risk, market-data, account-state and latency health.

Typed actions are `StopNewOrders`, `CancelAllOrders`, `ReduceExposure`, `FlattenImmediately` and `StopSession`, each with authorization, escalation, idempotency and venue-capability policy. The switch journals trigger/evidence/action and remains operable under control-plane/database degradation.

Fault tests block/crash the strategy loop, stale feeds and disconnect execution while proving bounded trigger-to-action behavior. Resume always requires safe reconciliation and explicit policy.

# Property and model test package plan

Generate valid and invalid sequences against reference models and invariants. Core properties include filled quantity bounds; legal order transitions; reduce-only cannot increase exposure; position/lot quantity conservation; balanced ledger; reservation conservation; no unavailable negative cash unless policy permits borrowing; monotonic event/journal sequences; deterministic seeds; idempotent retry/reconciliation; and terminal state rules.

Market-data properties cover ordered books, snapshot lineage, bar OHLC validity, no implicit empty bars, no look-ahead, watermark monotonicity/closure and bitemporal availability. Portfolio/accounting cover currency conversion, reversals, settlement, aggregation, target/demand conservation, exact virtual-fill attribution and shared capital reservations. Scenario-risk properties cover shock direction, tail bounds where mathematically applicable and projected intent consistency. Recovery properties compare uninterrupted execution with crash/replay/reconcile execution.

Generators record seeds and shrink failing cases to durable fixtures. Properties run under sanitizers where practical and become regression tests after every found defect.

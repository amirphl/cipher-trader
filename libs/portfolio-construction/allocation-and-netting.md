# Capital allocation, order netting, and attribution submodule plan

Own hierarchical capital/risk budgets and deterministic demand aggregation. Allocation inputs identify available/reserved resources by asset and scope, strategy priorities, current/projected exposure, scenario-risk consumption, and policy version. Resource transfer between strategies creates a new allocation version and audit record.

Netting groups contain all source demands, eligible constraints, net exact quantity, residual, and attribution cursors. Partial fills and corrections allocate virtual executions without mutating original demands. Pro-rata is the initial generic policy with deterministic largest-residual or registered alternative rounding; venue/client-specific policies remain plugins.

Self-trade prevention runs before transmission and again when revisions make working orders cross. Policy distinguishes internal portfolio netting from exchange-facing execution. Tests prove quantity/fee/PnL attribution, reservation conservation, replacement/cancel behavior, overfill handling, recovery, and stable results independent of strategy registration order.

# Pre-trade risk submodule plan

Evaluate every aggregated/netted intent before durable transmission using an immutable snapshot and ordered rule set. Strategy-level checks run before portfolio allocation/netting; final account-level checks run afterward with projected post-intent actual/scenario state. Rules cover strategy/account authorization, allocation budget, session/market/account health, instrument/listing status, capabilities, exact precision/minimums, price bands, quantity/notional, cash/reservations, margin/leverage, reduce-only, exposure/concentration, Greeks, factor/tail/stress limits, order rates, self-trade prevention, DEX slippage/gas, and restricted actions.

Rules return typed decisions with reason, severity, inputs and version. Resize is allowed only where configured and explicit to the strategy/OMS; otherwise reject. Missing/stale required inputs fail closed. Rule plugins cannot mutate state.

Test rule ordering/composition, all boundary values, concurrent-looking intents serialized by the session, override authorization, recovery state, and audit replay. Differential tests preserve Jesse insufficient-margin and protective/reduce-only behavior.

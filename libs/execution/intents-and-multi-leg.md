# Execution intents and multi-leg submodule plan

Define a tagged execution-intent family for CLOB orders, RFQs, and DEX swaps with common strategy/session/account correlation but mechanism-specific constraints. Converting an intent to venue commands requires risk approval, capabilities, exact normalization, and durability policy.

Multi-leg intent groups declare legs, ratios, net debit/credit or price constraints, desired atomicity, ordering/hedging policy, contingency, timeout, and failure/unwind policy. They do not assume a venue supports native complex orders. Each leg retains its own order/swap lifecycle while the group exposes aggregate progress and risk.

Tests cover capability negotiation, partial leg fills, reject/cancel/timeout, adverse movement, hedge/unwind, recovery/reconciliation, duplicate commands, option spreads/straddles/condors/calendars, and cross-venue prohibition/permission. Strategies never receive fictitious atomic guarantees.

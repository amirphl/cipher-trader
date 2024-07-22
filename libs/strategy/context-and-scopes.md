# Strategy context, routes, and scopes submodule plan

Define read-only market, portfolio, target/allocation, order, execution-algorithm, actual/scenario risk, clock, indicator, parameter, logging, annotation, feature, and model views plus command services. Each view is scoped by strategy authorization and snapshot boundary. Target/intent commands pass through portfolio construction, shared reservations and final account risk; strategies cannot select internal-netting overrides or routing/model artifacts outside their scope.

Strategy scope declares accounts, instruments, venues, currencies, subscriptions, execution permissions, and portfolio aggregation. Multi-leg/options strategies share one scope; data-only subscriptions do not create positions. Routes translate legacy exchange/symbol/timeframe/strategy records into subscriptions and scopes while removing the same-quote and one-route-per-pair architectural limits.

Validate duplicate/conflicting subscriptions, unavailable capabilities, missing strategy/plugin, inaccessible instruments, and cross-account actions before session start. Tests cover route input order, overlapping data/trading routes, common warmup, multiple currencies/venues, and denial outside scope.

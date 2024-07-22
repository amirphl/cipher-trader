# `strategy` library plan

## Responsibility

Define the separately versioned advanced Strategy SDK, Jesse-compatible `SimpleStrategy` facade, controlled context, lifecycle callbacks, portfolio subscriptions/scopes, parameters, state snapshots, watch lists, annotations, feature/model ports and logging. Plugin loading is owned by `plugin`; in-process versus isolated hosting is a runtime composition.

## API layers

The advanced API receives typed bars, quotes, fills, timers, lifecycle events, and a context. Context offers read-only market/portfolio/clock views plus command-oriented orders/risk/timers/annotations/features/logging services. It never exposes mutable engine stores.

`SimpleStrategy` translates familiar `should_long`, `should_short`, `go_long`, `go_short`, `should_cancel_entry`, `update_position`, filters, buy/sell/take-profit/stop-loss declarations, and lifecycle hooks into explicit intents and subscriptions. Compatibility semantics for order replacement, protective orders, reset timing, route callbacks, forming candles, and cached strategy properties are specified by fixtures.

## Multi-asset model

A strategy owns a declared portfolio scope and subscriptions rather than one symbol/position. Scopes can include multiple accounts, currencies, legs, venues, and underlying/derivative relationships. Authorization prevents access or order submission outside scope. Routes remain a compatibility/configuration construct.

## Parameters and artifacts

Parameter schemas carry types, ranges, defaults, constraints, optimization hints, and version. Strategy packages declare metadata, ABI/API requirement, capabilities, configuration schema, and reproducible digest. Chart and ML outputs are typed observations, not mutable global arrays.

## Runtime safety

Trusted strategies may run in-process; untrusted or reloadable strategies use an isolated worker protocol with identical callback semantics. A monotonic-clock watchdog observes callback budgets and drives explicit safety policy. Versioned state snapshots support restart first; transactional hot reload is a future P2 capability and cannot weaken plugin trust or reconciliation.

## Verification

Port representative and test strategies as compatibility fixtures. Cover all current Strategy properties/hooks, partial entries/exits, simultaneous protective orders, route events, metrics/watch lists/logs/charts, ML feature order, multi-instrument access, invalid definitions, and state reset/isolation. Usability review is a completion gate alongside parity.

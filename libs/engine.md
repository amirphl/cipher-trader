# `engine` library plan

## Responsibility

Own event envelopes, deterministic sequencing, the single-writer session loop, real/simulated clock integration, timer scheduling, dispatch phases, bounded channels, lifecycle, immutable session configuration, state snapshots for observers, and mode-neutral orchestration.

## Session composition

A session receives ports for event sources, execution, journal/snapshot, telemetry, and strategy factories. It owns market state, OMS, portfolio, accounting, risk, strategies, random streams, and timers. Backtest/paper/shadow/live differences are injected implementations. No service locators or global store/router/config exist.

## Dispatch and safety

The event loop assigns or validates total order, closes watermark-driven availability boundaries, groups atomic availability, updates state through named stages, queues derived events, validates invariants, and exposes read-only snapshots. Execution/account facts get lossless handling; overload policies are event-class-specific. Callback time budgets and exception policies are explicit. Strategy targets/intents pass through portfolio construction, allocation/netting and shared reservations before final account-level risk and OMS/EMS dispatch.

## Canonical and accelerated implementations

The canonical event engine handles live, paper, shadow, exact record/replay and reference backtests. A separately implemented accelerated research engine may use column batches, cached feature graphs, vector kernels or skip spans only when the formal trading-semantics specification proves them unobservable: no eligible callback, order/position/liquidation effect, timer, stateful transformation or required observation. Unsupported cases fall back to canonical dispatch.

Both implementations consume the same normalized event/strategy/allocation/OMS/accounting/risk contracts. Exact fields must match byte-for-byte and analytical fields use specification-owned tolerances. Every fast optimization has a feature flag, correctness fingerprint and differential suite; “fast mode” is never a weaker semantic mode. Eligibility analysis declares callbacks, timers, forming bars, stateful features, observations, random streams, external effects and multi-instrument dependencies; unknown behavior visibly falls back to canonical execution.

## Migration and verification

Absorb Jesse app/store/router and backtest replay orchestration while redistributing domain state to owners. Test event ties, route order, sparse timelines, timers, cancellation, queue pressure, shutdown, callback failure, snapshots, deterministic replay, and mode equivalence. Byte-identical canonical state for a frozen event file is the phase gate.

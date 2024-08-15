# Events and determinism plan

## Event contract

All facts entering a session become typed immutable events. Families include market data, order/execution, account, funding/interest, timers/sessions, instrument lifecycle, options exercise/assignment/expiry, and blockchain block/transaction/reorg events. Commands and intents are distinct from facts: a submit request is not an acknowledgment, and a swap intent is not a mined transaction.

Each event carries applicable exchange-event, gateway-receive, normalized and monotonic local-receive timestamps, source identity, optional venue/source sequences, session correlation, schema ID/version and an ingestion sequence assigned exactly once. Timestamp domain/quality is explicit; original values are never overwritten by clock correction. Monetary values are exact domain types. Analytics-only values may be floating point under the numerical-semantics policy.

## Ordering policy

The sequencer computes a deterministic order under `docs/spec/event-ordering.md` and `docs/adr/0003-watermark-boundaries.md`. Every required market source publishes a monotonic normalized-event-time watermark; heartbeats advance it without synthetic events, and historical end-of-input is terminal. Boundary `T` closes when all healthy required sources have watermark greater than `T`, or when a journaled source-timeout policy closes a degraded boundary and invokes risk. Within closed boundaries, account/execution facts, market facts, derived execution/lifecycle, risk, timers, strategies, allocation/netting and observations follow the normative stage order. Execution/account ingress never waits behind unrelated market watermarks.

The policy must preserve the Jesse regressions for sparse timestamps, common warmup starts, generated timeframes, opening gaps, protective-order ordering, and route-order independence. Dense and sparse data use one native model; optimized batching is permitted only when it can prove the same observable boundary behavior.

## Deterministic inputs

A reproducibility descriptor contains build identity, configuration digest, data-set checksums, instrument/catalog versions, strategy/plugin versions, random seeds, simulation-model versions, timezone database version, and ordering-policy version. Research results store this descriptor.

Random services use addressable counter-based streams keyed by seed, trial, named model stream and logical index so adding a consumer or changing worker count does not perturb unrelated results. Generator and distribution-transform versions enter the descriptor. Wall-clock time, thread scheduling, unordered-container iteration, locale, implicit timezone state and runtime CPU dispatch cannot silently influence a deterministic run.

## Dispatch stages

For each boundary the engine validates and applies source facts, updates market/account state, evaluates execution effects and lifecycle events in the documented order, runs risk reactions, invokes eligible strategies, validates resulting intents, persists required records, and publishes observations. Reentrant event mutation is forbidden; derived events enter a controlled queue for a later dispatch stage.

## Journal and replay

Journal records use independently versioned schema/message IDs, envelopes, checksums, monotonic sequence numbers and explicit durability class; raw Rust layouts are never persisted. Replay detects gaps, duplicates, corrupt tails and unsupported versions. Snapshots record the last applied journal sequence. Recovery never treats a snapshot as proof of venue truth; live restart always reconciles.

## Verification

- Golden replay produces identical canonical state and report bytes for identical descriptors.
- Property tests randomize equal-time events and prove the documented tie breakers.
- Dense versus sparse, step versus accelerated, and single versus multi-route fixtures have matching externally observable results.
- Fuzzers target envelopes, deserialization, ordering keys, state-machine dispatch, and recovery tails.
- Benchmarks report events per second without relaxing ordering or callback semantics.

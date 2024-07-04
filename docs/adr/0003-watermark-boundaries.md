# ADR-0003: Watermark-driven availability boundaries

Status: Accepted

## Context

Atomic multi-instrument callbacks require a rule for deciding that every same-time fact has arrived. Sorting a historical file is insufficient for live operation, while unbounded waiting destroys liveness and unrelated execution facts must remain lossless.

## Decision

Every required market source publishes a monotonic event-time watermark; heartbeats can advance it without synthetic market events. Boundary `T` closes only when every healthy required source has watermark greater than `T`, or a journaled source-timeout policy closes a degraded boundary and invokes risk. Historical end-of-input is terminal.

Execution/account facts use lossless independent ingress lanes and are not delayed by unrelated market watermarks. Watermark transitions and closure reasons are journaled. Late post-closure facts become corrections at new availability boundaries and never rewrite past live callbacks.

## Consequences

Sources must document timestamp/heartbeat/sequence semantics and allowed skew. Idle sources and timeout behavior become first-class health concerns. Replay can reproduce exactly what was known rather than benefiting from future file contents.

## Verification

Fixtures cover idle/heartbeat sources, skew, degraded timeout, equal-time execution/market facts, corrections, reconnect, and route permutations. Canonical and accelerated paths produce the same boundary fingerprints.

# Implementation-entry and artifact readiness plan

## Current status

The repository remains a documentation-only planning set. The next work item is implementation, beginning with the canonical vertical slice and its executable evidence. Follow `delivery/implementation-order.md` for the authoritative grouped sequence and `delivery/first-vertical-slice.md` for the first product slice. No performance, recovery, compatibility, or venue-certification claim is accepted from planning prose alone.

## Implementation entry scope

Implementation starts with a deliberately narrow product:

1. Frozen Jesse baseline and one tiny strategy fixture.
2. Strong IDs, exact values, clocks, versioned configuration, and canonical encoding.
3. One instrument/catalog snapshot and one immutable bar dataset.
4. Canonical event ingress, watermarks, timers, and single-writer session.
5. Strategy callback, order intent, allocation/netting, pre-trade risk, OMS, and simulated venue.
6. Fill, position, balanced ledger, valuation, report, journal, snapshot, and deterministic replay.
7. One real venue adapter skeleton exercised through captured payloads, replay, paper, shadow, testnet, and human-approved limited canary gates.

The accelerated engine, broad indicator port, additional venues, full control plane, and mature asset-class pilots follow the reference semantics. Exploratory work can inform ADRs but cannot bypass correctness gates.

## First implementation artifacts

The first implementation changeset must establish:

- CMake/Conan presets and dependency lock; formatting, warnings, static analysis, and CI skeleton.
- Versioned public schemas and compatibility fixtures listed in `architecture/schema-artifact-catalog.md`.
- Accepted foundation ADRs under `docs/adr/`.
- Executable golden fixtures extracted from the pinned Jesse revision.
- Unit/property tests for exact arithmetic, IDs, time, configuration, and state machines.
- Deterministic event-file replay with a canonical state fingerprint.
- Benchmark harness and correctness fingerprints before any optimized kernel.
- Threat model and failure-policy matrix for the slice.
- Installation/developer commands that work on the supported compiler matrix.

## Gate ownership

Every artifact has an owner, version, test, and release evidence location. A placeholder or unchecked box is not completion. Semantic changes update the specification, ADR/supersession, fixture, both-engine conformance obligation, and migration note together.

## Early external-risk discovery

A thin venue vertical slice begins after the canonical order/accounting path is stable enough to consume real facts. Historical import, public live data, private account data, paper, and shadow precede real order transmission. Testnet behavior is not treated as production-fill realism. Mainnet canary requires human approval, withdrawal-disabled credentials, strict exposure limits, independent kill switch, reconciliation evidence, and rollback.

## Accelerated-engine admission

Acceleration is admitted per strategy/workload capability, not by a global assumption. Eligibility analysis records callback subscriptions, timers, mutable/forming-bar access, stateful features, external side effects, random streams, observations, multi-instrument dependencies, and lifecycle interactions. Unknown or unsupported behavior uses canonical execution and reports the fallback. Differential fingerprints gate every optimization flag.

## Definition of the first successful implementation milestone

The milestone passes only when identical frozen inputs reproduce reviewed orders, fills, positions, balances, fees, PnL, report fields, and journal/state fingerprints; crash/replay tests recover the same knowable state; the benchmark harness records its baseline; and the real-feed/paper composition demonstrates that external facts use the same canonical path.

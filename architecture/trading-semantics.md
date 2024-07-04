# Trading semantics architecture plan

## Scope and authority

This document defines the relationship between the formal specifications in `docs/spec` and all runtime implementations. The specification, not either engine's control flow, is authoritative for event visibility, order transitions, fills, accounting, time, bars, margin and numerical behavior.

## Two engines, one observable model

The canonical engine processes every watermark-closed ordered boundary and is mandatory for live, paper, shadow, exact replay and reference backtests. The accelerated research engine may batch columns, skip inert spans, precompute transformations and run vector kernels, but it must emit the same observable callbacks, targets/intents, allocation/netting decisions, state transitions, ledgers and terminal state within field-specific numerical tolerances. Eligibility analysis declares callbacks, timers, forming bars, stateful features, random streams, external effects, observations and multi-instrument dependencies. Unsupported or unknown behavior visibly falls back to canonical execution instead of changing semantics.

The equivalence contract distinguishes exact fields (IDs, exact amounts, order states, journal order) from tolerance-governed analytical fields. Each optimization declares its proof obligation and a disable switch. Differential tests use identical immutable inputs, addressable random streams and reproducibility manifests.

## Change control and completion

Every semantic change receives an ADR, specification version, migration note, golden fixtures and both-engine conformance tests before implementation promotion. Live adapters may add source-specific normalization policies but cannot redefine trading semantics. The architecture is complete when every semantic state transition can be cited to one spec clause and exercised in canonical/accelerated parity tests.

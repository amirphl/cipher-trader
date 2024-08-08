# Canonical schema and implementation-artifact catalog

## Purpose

This catalog converts documentation contracts into the machine-readable artifacts required by implementation. Generated code is derived from canonical schemas; hand-written generated output is not an independent authority.

## Foundation artifacts

| Artifact | Canonical content | Initial proof |
| --- | --- | --- |
| Strong ID schema | every durable/correlation ID, byte/text form, generation source | round-trip, collision, invalid-input vectors |
| Exact decimal schema | coefficient, scale, range, increment, rounding policy | arbitrary-precision golden vectors |
| Time schema | clock domain, unit, precision, quality, host/boot identity | cross-domain and DST/tzdb fixtures |
| Error schema | stable domain/code, retryability, safe context, cancellation | adapter/IPC/API mapping tests |
| Config schemas | module-owned fields, provenance, defaults, constraints, versions | unknown-key, precedence, digest tests |
| Capability/schema registry | stable IDs, versions, owners, lifecycle, feature negotiation | uniqueness and compatibility CI |

## Trading artifacts

- Event envelopes for source facts, commands, effects, and observations, including source/watermark/ingestion metadata.
- Instrument, listing, account, calendar, fee/margin/collateral schedule, symbology, and catalog snapshot schemas.
- Order intent/revision/command/fact, fill/correction, contingency/multi-leg group, allocation/netting decision, risk decision, reconciliation, and execution-algorithm state schemas.
- Position/lot, valuation/conversion, ledger transaction/posting/reservation/reversal, scenario-risk, and exposure schemas.
- Simulation model/fidelity/calibration, latency, transaction cost, fill explanation, and sensitivity-result schemas.
- Raw/derived dataset, alternative-data revision, quality finding, lineage, feature graph, experiment, and reproducibility schemas.

## Runtime and public artifacts

- Journal envelope/segment/index, snapshot, strategy state, recorder, replay bundle, and state fingerprint schemas.
- Worker lease/command/progress/checkpoint/result/failure, scheduler resource, and remote-artifact reference schemas.
- Versioned Strategy SDK and plugin C ABI headers with ownership/callback/thread rules and compatibility fixtures.
- REST/OpenAPI, WebSocket topic/cursor, CLI machine-output, notification, and model-registry schemas.
- Dashboard order blotter, portfolio/scenario risk, lineage, experiment comparison, deployment, and replay-debugger DTOs built from the same public contracts.

## Compatibility requirements

Every artifact declares schema ID, semantic version, owner, canonical encoding, field-number/ID allocation, required/optional behavior, unknown-field policy, compatibility window, deprecation, migration/upcaster, and fixture corpus. IDs are never reused. Exact decimals and timestamps have canonical byte representations independent of language.

CI tests oldest supported reader/writer pairs, unknown fields, corruption, size/depth bounds, deterministic hashes, and generated-code drift. Durable artifacts require longer read support than network APIs. Old/new ABI plugins compile under supported compilers and standard libraries.

## Implementation sequence

Create foundational and canonical vertical-slice schemas first. Add only the fields required by the normative specifications and vertical slice, while reserving extension mechanics. New module implementation adds its canonical schema and fixtures before optimized code. Schema review includes domain, security, compatibility, and storage/API owners where relevant.

## Frozen IP-02 foundation registry

The initial frozen descriptors live in `schemas/foundation/v1/registry.json`: strong ID, exact decimal, timestamp, error, config, event envelope, schema registry, RNG manifest, and artifact. Every fixture is SHA-256-bound and checked by `tools/schema_conformance.py`; valid and invalid corpus entries live under `tests/fixtures/foundation/compatibility/v1`. Changes to mandatory fields, owners, canonical encoding, IDs, or compatibility policy return to IP-02 and rerun downstream gates.

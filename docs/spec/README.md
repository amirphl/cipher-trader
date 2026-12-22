# Trading semantics specification set

These specifications are normative, implementation-independent version-1 contracts. They define event/watermark ordering, order transitions, exact position/accounting, fill fidelity/calibration, margin/liquidation, bars, time and numerical behavior using explicit rules, state tables, invariants and conformance requirements.

`docs/adr/` records the foundational implementation decisions. `architecture/schema-artifact-catalog.md` maps these contracts to machine-readable artifacts created during implementation. `tests/` owns executable proof and `architecture/production-readiness.md` owns release evidence.

Every semantic change requires an ADR or supersession, specification version change, compatibility classification, migration note, reviewed fixtures and canonical/accelerated conformance where applicable. No specification embeds Rust memory layouts or venue SDK types. Venue adapters may normalize source behavior but cannot weaken these contracts.

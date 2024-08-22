# `core` library plan

## Responsibility

Own universally reusable value types and policies: strong IDs, dependency-free duration/instant primitives, source/session correlation, expected error envelopes, configuration/feature-flag primitives, version/schema identifiers, byte/text utilities, memory/layout policy and small serialization-neutral records. Trading clock domains and synchronization belong to `time`.

## Public surface

IDs are distinct types for session, strategy, plugin, venue, account, instrument, order, fill, trade, job, dataset, transaction, request and journal sequence. Errors have stable categories/codes, safe messages, retryability and nested context without depending on HTTP or JSON. Typed timestamp domains build on core primitives in the `time` library.

Configuration values are immutable after validation, carry provenance, support redacted display, and produce a canonical digest. Clock ports cover real and simulated time without exposing Tokio. Core supplies no trading concepts beyond opaque identifiers.

## Dependencies

Prefer the Rust standard library. The approved `sha2` crate supplies standard SHA-256 behavior. `chrono`/`chrono-tz` belong to the `time` package behind checked compatibility ports where standard-library timezone support is insufficient. Third-party UUID or serialization libraries require an ADR. Core never depends on networking runtimes, databases, JSON libraries, logging implementations, or higher domains.

## Implementation stages

1. Define type, naming, unit, overflow, comparison, hashing, and formatting policies.
2. Add IDs, time, clock, error, version, configuration-source, and canonical-digest contracts.
3. Add deterministic canonical encoding primitives needed by journals/tests without choosing a public storage format.
4. Prove behavior on supported Rust targets and explicit visibility rules.

## Verification and completion

Test invalid/default construction, parsing, overflow, time conversion, DST/tzdb behavior, monotonic versus wall clocks, redaction, canonical digest stability, hash/equality, and error propagation. Fuzz parsers. Completion requires no implicit conversion between unrelated IDs or units and successful use by the first vertical slice.

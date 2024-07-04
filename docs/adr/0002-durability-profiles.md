# ADR-0002: Strict and low-latency durability paths

Status: Accepted

## Context

Strict crash recovery requires an order intent to be durable before transmission. A blanket prohibition on filesystem activity in every hot path conflicts with that requirement. Asynchronous journaling creates a bounded but real loss/ambiguity window.

## Decision

Strict and low-latency durability are separate typed profiles. Strict mode includes the journal durability acknowledgment in intent-to-send latency and never transmits before the required durable boundary. Group commit is permitted only with deterministic ordering and per-intent recoverability. Journal overload blocks strict-mode transmission and triggers risk/health policy.

Low-latency mode transmits first, journals asynchronously, records and meters its durability gap, and requires reconciliation after restart. Queue pressure never silently switches a session from strict to low-latency durability.

## Consequences

Strict-mode SLOs include storage behavior and require an appropriate dedicated journal device/path. Low-latency deployment accepts an explicit recovery exposure and needs tighter reconciliation/operational controls. Benchmark reports identify the durability profile.

## Verification

Crash tests terminate before/after append, flush, acknowledgment, send, venue response, and recovery. Tests prove no strict-mode send precedes its durable boundary, no silent profile downgrade, and bounded low-latency exposure.

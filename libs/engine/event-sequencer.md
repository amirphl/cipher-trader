# Event model and sequencer submodule plan

Own event envelopes, source watermark/heartbeat policy, ordering keys, source-specific sequence policy, ingestion sequence assignment, late/duplicate classification, closed equal-time atomic batches, and canonical replay order. Commands/intents and facts use distinct envelopes.

Boundary closure and intra-boundary ordering follow `docs/spec/event-ordering.md`: every healthy required market source must advance beyond the boundary, with journaled heartbeat/end-of-input/degraded-timeout evidence. Closed boundaries apply eligible account/execution facts and then market facts ordered by normalized time, stable `SourceId`, validated source sequence and ingestion sequence. Execution/account lanes are lossless and independent of unrelated market watermarks. Each adapter documents absent/reset/wrap behavior and late corrections; sequencer/watermark/closure policies are versioned and stored in reproducibility descriptors.

Tests permute inputs, reverse route/source registration, inject sequence gaps/resets/duplicates/late events, and compare canonical state. Fuzz ordering keys. Completion requires deterministic order on all supported sources and an ADR for each venue/protocol exception.

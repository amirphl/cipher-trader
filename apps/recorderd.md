# `recorderd` application plan

## Responsibility and boundary

`recorderd` optionally runs the append-only market/account event recorder as a separate process. It captures raw frames where permitted plus normalized events before strategy processing, preserving source metadata, four timestamps, sequence/gap status, schema versions and checksums.

## Operation

Inputs use bounded loss-aware transports. Critical loss trips a visible failure rather than producing a silently incomplete dataset. Where certified for realism capture, correlate raw/normalized market state with redacted order intents, commands, acknowledgements, fills, fees, clock uncertainty and reconciliation outcomes under `architecture/simulation-calibration.md`. Segments rotate atomically, recover corrupt tails, encrypt/protect secrets and attach catalog lineage. Retention and export occur off the ingest path.

## Verification and completion

Replay tests prove that a recorded session reconstructs exactly what the engine observed. Fault tests cover disk-full, restart, partial segment, duplicate frame, schema evolution and transport backpressure. Deployment may embed this function in `traderd`; process separation must not alter journal semantics.

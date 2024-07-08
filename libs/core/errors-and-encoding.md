# Core errors and canonical encoding submodule plan

Define stable error domains/codes, safe operator and user messages, retryability, severity, source context, nested causes, and cancellation/timeouts. Expected operational failures use value-based results; exceptions are contained at third-party/application/plugin boundaries and never drive normal order flow.

Canonical encoding primitives provide deterministic field ordering, integer and exact-decimal representation, strings/bytes, version tags, checksums, and forward-compatible envelopes without choosing HTTP JSON or PostgreSQL types. They support journal fingerprints, result digests, and tests.

Map legacy Jesse exceptions into new domains and API problem details. Verify error propagation across adapters/plugins/process IPC, redaction, unknown versions/fields, corrupt and oversized input, deterministic bytes, and allocation failure policy. Completion requires every public operation to document its error set and cancellation behavior.

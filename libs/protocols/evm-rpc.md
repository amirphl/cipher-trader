# EVM RPC protocol submodule plan

Own JSON-RPC envelopes, quantities/data encoding, batch/request correlation, subscription framing and typed protocol errors. Chain/venue adapters own method selection, confirmations, reorg and transaction semantics.

Parsing is bounded and secrets are redacted. Fixtures cover malformed hex, missing/extra fields, batch disorder, duplicate IDs, provider error variants and subscription reconnect. The existing adapter RPC plan migrates onto this protocol foundation.

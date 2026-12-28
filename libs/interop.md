# `interop` library plan

## Responsibility

Own stable language/data interchange at the research boundary. Initial submodules provide Python bindings and Arrow-compatible memory exchange while the trading engine and authoritative models remain Rust.

## Boundary

Interop exposes versioned public SDK/query records, immutable or explicitly borrowed buffers and controlled exception/status translation. It cannot expose private Rust ABI, raw session mutation, database handles or venue-network clients. Large tabular data never defaults to JSON.

## Verification

Test ownership, lifetime, thread/GIL behavior, schema metadata, nulls, chunking and version mismatch. Benchmarks enforce copy and conversion budgets. Completion requires notebooks and batch Python workflows to consume the same cataloged artifacts as native research.

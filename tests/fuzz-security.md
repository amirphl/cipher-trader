# Fuzz and security test package plan

Use cargo-fuzz/libFuzzer for exchange/provider JSON, WebSocket frames, HTTP headers/bodies, FIX decoders/mappers, CSV/custom data, Arrow/Parquet boundaries where safe, event/journal/snapshot/IPC deserialization, plugin manifests/ABI, symbol catalogs, DEX RPC/ABI/transactions, and order state machines. The separate `fuzz` package contains the current ID, decimal, and timestamp parser targets.

Seed corpora use sanitized captured fixtures and generated valid messages. Dictionaries reflect protocol tokens without secrets. Fuzz targets enforce size/depth/count/time limits and run with AddressSanitizer on the pinned nightly toolchain. Selected concurrency targets run with ThreadSanitizer or deterministic model tests outside cargo-fuzz/libFuzzer; Miri covers safe Rust ownership and supported FFI boundaries.

Security regression tests cover path traversal/symlinks, unsafe imports/exports, auth/authorization, token replay, secret/log redaction, decompression/resource exhaustion, malicious plugin manifests, signer intent substitution, and test-route/database guards. Crashes and hangs retain minimized artifacts with provenance.

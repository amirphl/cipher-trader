# Fuzz and security test package plan

Use Clang libFuzzer for exchange/provider JSON, WebSocket frames, HTTP headers/bodies, FIX decoders/mappers, CSV/custom data, Arrow/Parquet boundaries where safe, event/journal/snapshot/IPC deserialization, plugin manifests/ABI, symbol catalogs, DEX RPC/ABI/transactions, and order state machines.

Seed corpora use sanitized captured fixtures and generated valid messages. Dictionaries reflect protocol tokens without secrets. Fuzz targets enforce size/depth/count/time limits and run with ASan/UBSan; selected concurrency targets run with TSan outside libFuzzer.

Security regression tests cover path traversal/symlinks, unsafe imports/exports, auth/authorization, token replay, secret/log redaction, decompression/resource exhaustion, malicious plugin manifests, signer intent substitution, and test-route/database guards. Crashes and hangs retain minimized artifacts with provenance.

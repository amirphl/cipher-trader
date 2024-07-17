# `protocols` library plan

## Responsibility

Own protocol framing, codecs and schema bindings independently of venue behavior: HTTP, WebSocket, FIX, SBE, Protobuf, MessagePack and EVM RPC initially, with FAST/ITCH/OUCH/proprietary multicast seams. Venue adapters compose these pieces and own venue semantics.

## Boundary and policy

Each protocol target has bounded parsing, fuzz corpora, version negotiation and redacted diagnostics. SBE may serve hot binary feeds; SBE or Protobuf may encode durable events subject to journal rules; MessagePack may serve worker control. Large analytics data remains Arrow/Parquet.

## Verification

Conformance uses official specifications and licensed fixtures. Untrusted input is allocation/size bounded and sanitizer/fuzz tested. Optional institutional dependencies cannot become transitive requirements for ordinary builds.

# `journal` library plan

## Responsibility

Own append-only durable event streams, segment/index formats, integrity, durability classes, schema evolution and snapshot sequence coordination. Storage supplies filesystem/object-store primitives; event supplies envelopes; replay consumes readers.

## Format and lifecycle

Every record carries schema/message IDs and versions, journal sequence, timestamps/provenance, payload length and checksum. Watermark transitions, boundary closure reasons, target/allocation/netting decisions, algorithm/model/routing activations and fencing epochs are first-class correlated records where applicable. Never persist raw Rust structs. Writers recover truncated tails, rotate segments atomically and acknowledge only at the configured durability boundary. Raw and normalized streams are distinguishable but correlatable.

## Verification

Golden journals remain readable across supported releases. Fault tests cover partial writes, corruption, disk-full, duplicate append, rotation and snapshot cut points. Completion requires deterministic iteration, explicit unsupported-version errors and tooling to inspect/export without loading engine code.

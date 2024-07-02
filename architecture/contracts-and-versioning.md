# Public contract and versioning plan

## Independently versioned contracts

Maintain separate semantic versions and compatibility matrices for the Strategy SDK, plugin ABI, REST API, WebSocket event API, journal envelope/schema, dataset/alternative-data schema, configuration schema, worker protocol, portfolio/allocation/execution-algorithm state, scenario/model artifacts, calibration/TCA artifacts, frontend DTOs and CLI machine output. Product release numbers identify a tested bundle; they never substitute for contract versions.

## Compatibility policy

Each contract declares backward/forward compatibility, unknown-field behavior, feature negotiation, minimum/maximum supported versions and deprecation window. Public API removal normally follows introduction of a replacement, deprecation for at least two major product releases, telemetry proving migration readiness and a published removal note. Durable journal/data contracts require longer read compatibility than network APIs.

## Governance and proof

Schema registries own IDs and prohibit reuse. CI exercises the oldest supported reader/writer pairs and rejects accidental ABI or wire changes. Generated bindings are artifacts of canonical schemas, not separate authorities. Completion requires machine-readable compatibility metadata, fixture corpora, migration tools where needed and release notes for every contract delta.

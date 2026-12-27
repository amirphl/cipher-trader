# `event` library plan

## Responsibility

Own implementation-neutral event envelopes, schema/type registries, correlation/causation metadata and source-versus-command-versus-effect taxonomy. Trading meaning comes from `docs/spec`; serialization comes from protocols/journal adapters.

## Event families

Market facts include trades, quotes, book snapshots/deltas, L3 add/modify/delete, auctions, indicative prices, mark/index prices, funding, open interest, liquidations, bars and extensible news/chain/corporate actions. Other families cover accounts, orders/executions, timers, lifecycle and strategy observations.

## Boundaries and proof

Envelopes carry schema ID/version, four timestamps as applicable, source sequence, ingestion sequence and provenance without exposing raw Rust layout. Registries reject reused IDs and unknown mandatory semantics. Round-trip, compatibility and fuzz fixtures cover every family before promotion.

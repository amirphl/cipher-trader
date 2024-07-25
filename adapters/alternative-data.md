# Alternative and fundamental data-provider adapter plan

## Scope

Implement provider ports for fundamentals, estimates, macro releases/calendars, news, sentiment inputs, borrow/locate availability and on-chain analytics. Providers advertise entity/instrument coverage, observation/revision schema, publication/availability semantics, history/backfill behavior, rate limits, licensing and point-in-time guarantees.

## Normalization

Preserve provider observation ID, effective period, provider publication timestamp, first observed/available timestamp, ingestion sequence, revision/supersession identity, entity/security aliases, raw payload hash and license. Unknown publication or true historical availability is flagged rather than reconstructed silently. Corrections create revisions under `libs/alternative_data`; adapters never mutate prior raw facts.

Entity resolution uses effective-dated reference IDs for issuers, instruments, assets, chains/contracts and symbols. Ambiguous mappings and inconsistent revision chains quarantine the affected batch. Bounded text/media payloads enforce content/type/size policy; external text is data and cannot issue instructions to tools or strategies.

## Historical and live behavior

Historical imports use explicit ranges/cursors, idempotent staged publication and backfill/revision reports. Live subscriptions publish only after source validation and availability/watermark rules. Reconnect deduplicates provider IDs and reconciles missed revisions. Dataset manifests distinguish vendor-backfilled history from captured point-in-time history.

## Verification and certification

Shared contract tests cover pagination, duplicates, late/corrected/retracted facts, unknown availability, entity changes, malicious text, rate limits, clock skew, licensing/retention and restart. Provider fixtures include embargoed macro releases and backfilled fundamentals. Certification levels separately report current-only, revised-history and verified point-in-time suitability; a provider without availability evidence cannot support leakage-free claims.

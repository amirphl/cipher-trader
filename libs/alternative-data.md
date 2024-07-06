# `alternative_data` library plan

## Responsibility

Own point-in-time external research facts that are not ordinary tradable market ticks: fundamentals, estimates, macro releases, news, sentiment, borrow/locate availability, reference rates not already owned by reference data, and on-chain analytics. Providers remain adapters; this library owns availability, revision, entity mapping, and research semantics.

## Point-in-time contract

Every observation identifies stable entity/instrument IDs where applicable, observation/effective period, provider publication time, first system availability time, ingestion sequence, revision/version, value/schema, source quality, and license. `effective_time` and `availability_time` are never conflated. Corrections append superseding revisions without mutating prior versions.

Research queries are bitemporal: select facts known by the experiment's knowledge boundary and effective for the requested period. Backfilled vendor history must retain actual availability when known; unknown availability is flagged and cannot be presented as safe point-in-time evidence.

## Feeds and feature integration

Adapters normalize provider payloads and preserve raw provenance. Event-time transformations publish only when availability/watermark rules permit. Feature nodes declare lookback, release lag, revision policy, entity/as-of mapping, holiday/calendar treatment, and embargo/outcome horizon. Live and historical feature graphs share those rules.

Entity resolution handles issuer, asset, instrument, chain/contract, and symbol changes through reference data. Ambiguous mappings quarantine the observation. News/text payloads have bounded size, language/source metadata, content hash, and prompt/model safety when used by AI systems.

## Storage and verification

Store raw/revised facts as immutable datasets with partition/catalog lineage and licensed retention. Derived sentiment/signals identify model versions and are descendants rather than replacements for source facts.

Fixtures cover late/revised/backfilled fundamentals, embargoed macro releases, duplicate/conflicting news, symbol/issuer changes, borrow availability, on-chain reorg/finality, unknown publication time, bitemporal queries, train/test leakage, live/historical parity, and restart.

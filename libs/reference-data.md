# `reference_data` library plan

## Responsibility

Own effective-dated facts about assets, currencies, instruments/contracts, venues, calendars, symbology aliases, fees, margin schedules, rate curves and future corporate actions. It is distinct from mutable market data and position state.

## Model and dependencies

Permanent internal IDs identify entities; source symbols are effective-dated aliases scoped by venue/provider. Immutable catalog versions support `as_of` lookup and enter every dataset/reproducibility manifest. The library depends on core/time/exact numeric types and publishes snapshots to instruments, normalization, accounting, risk, valuation and adapters.

## Migration and proof

Migrate current exchange-info and instrument metadata behind importers that preserve provenance. Validate overlap/gap rules, alias collisions, delistings, schedule changes and historical lookup. Completion requires no engine logic to key identity by a display symbol and no historical run to consult unversioned current metadata.

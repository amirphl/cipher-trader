# Instrument catalog and capability metadata submodule plan

Provide versioned immutable catalog snapshots that resolve instruments, venue listings, aliases, status, precisions, calendars, fee/margin references, and execution/market-data capabilities. Catalog lookup is injected into sessions and pinned for reproducibility.

Capabilities are typed values with parameters, not venue-name conditionals: order types/time-in-force/amend/OCO/batch/client IDs/position modes/margin, depth and sequence semantics, RFQ, swap modes, permits/private relays, and provider data fields. Dynamic venue availability is health state, distinct from static support.

Migrate Jesse `info.py`, symbol catalog, provider capabilities, supported timeframes, and driver metadata. Tests cover alias search, cache/version changes, contradictory listings, capability negotiation, stale catalog fallback, pagination, and serialization. Session config fails before start when required capabilities are absent.

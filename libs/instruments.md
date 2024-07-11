# `instruments` library plan

## Responsibility

Define the domain behavior and validation of assets, currencies, instruments, calendars, contract lifecycles, execution mechanisms, precision/filter rules and capabilities. `reference_data` owns effective-dated catalog records, aliases, venue listings, fee/margin schedules and permanent-ID resolution.

## Model

An instrument has a stable ID plus a typed specification: spot, perpetual, dated future, FX spot, option, with extension points for equities, bonds, funds, CFDs, swaps, and AMM pools. Common metadata includes base/quote/settlement assets, tick and quantity steps, lot/multiplier, minimum quantity/notional, calendar, and status. Specialized contracts own funding/index/mark/margin data; value date/pip/lot/rollover; or underlying/strike/right/style/expiry/settlement/exercise rules.

Venue and execution mechanism are separate values. Listing metadata links an instrument to a venue symbol and supported mechanisms/capabilities. Symbol strings are labels, never identity or a parser-based substitute for metadata.

## Calendars and lifecycle

Calendars model timezone, weekly sessions, holidays, early closes, DST, breaks, settlement days, and rollover cutoffs. Crypto 24/7 is one calendar. Contract activation, suspension, expiry, exercise, assignment, cash/physical settlement, delisting, and symbol changes become versioned lifecycle facts.

## Dependencies and migration

Depend on `core`, `time` and immutable `reference_data` views. QuantLib calendar/pricing facilities may be adapted outside the domain model. Migrate Jesse exchange info, timeframes, symbol helpers, simulation model metadata and provider enums without preserving stringly identity or consulting current metadata during historical runs.

## Verification

Test invalid precision and contract combinations, rounding boundaries, catalog versioning, timezones/DST/holidays, option/future expiry, FX value dates, symbol aliases, and serialization round trips. Completion requires spot/perpetual parity plus valid dormant FX/option specifications before later pilots.

# Simulated margin and lifecycle models submodule plan

Compose funding, interest, fee, cross/isolated margin, maintenance, bankruptcy/liquidation, calendar, rollover, futures expiry, and option exercise/assignment/settlement models. The simulator emits the same normalized facts a live adapter would; portfolio/accounting/risk process them unchanged.

Rules are tied to instrument/venue policy versions and exact arithmetic. Liquidation trigger, price source, priority relative to fills, fee, insurance/deficit behavior, and account scope are explicit. Lifecycle events occur at calendar-aware boundaries and handle positions/orders still open.

Golden tests cover Jesse leverage/insufficient-margin/liquidation cases plus funding times, FX rollover/triple swap, futures expiry, option expiry/exercise/assignment, and deterministic restart across scheduled events.

# Spot, perpetual, and futures instrument submodule plan

Spot specifications define delivered base/quote assets, settlement timing, short/borrow availability through account policy, and listing filters. Perpetuals add contract form, multiplier, settlement/collateral, mark/index, funding schedule, and margin references. Dated futures add expiry, last trade, delivery/cash settlement, and contract cycle.

Linear, inverse, and quanto-like products are distinct formula policies; no generic `futures` boolean controls accounting. Instrument metadata is immutable/versioned and venue listings carry aliases and precision. Lifecycle handles activation, suspension, expiry, settlement, and delisting.

Tests port Jesse spot/perpetual assumptions and add multiplier/settlement/expiry cases. Completion requires execution, portfolio, accounting, risk, simulation, storage, and API to consume one instrument model without SpotExchange/FuturesExchange domain subclasses.

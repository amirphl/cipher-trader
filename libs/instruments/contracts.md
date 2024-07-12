# Instrument contracts submodule plan

Define common instrument metadata and typed specifications for spot, perpetual, dated future, FX spot, and option. Common fields cover IDs, venue listing, assets, tick/quantity/lot rules, multiplier, minimums, calendar, lifecycle status, settlement, and fee/margin references.

Perpetuals add funding currency/schedule, mark/index, and margin rules. Futures add expiry, delivery/settlement and contract cycle. FX adds pip/lot, value-date convention, sessions and rollover. Options add underlying, strike, right, style, expiry, multiplier, settlement and exercise/assignment rules.

Validation forbids meaningless combinations and hidden defaults. QuantLib adapters consume these records but cannot define them. Golden serialization/catalog tests and lifecycle scenarios cover contract activation through settlement. Completion includes forward-compatible tagged specifications and no spot/futures subclass branching in generic code.

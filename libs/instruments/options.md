# Option instrument submodule plan

Define underlying InstrumentId, strike, call/put right, exercise style, expiry and last-trade times, contract multiplier, settlement currency/type, exercise/assignment rules, listing status, and series/chain metadata. European and American are initial styles; extensions are tagged and validated.

Option identity never derives only from a display symbol. Corporate actions, adjusted multipliers/strikes, exercise cutoffs, cash versus physical delivery, and expired/delisted status are versioned lifecycle facts. The existing Jesse generic `Option` persistence record is unrelated and must not seed this model.

Tests cover canonical identifiers, calls/puts, strike scales, timezone/calendar expiry, invalid combinations, adjusted contracts, chain grouping, serialization evolution, and lifecycle. QuantLib consumes an adapter view but cannot define the trading contract.

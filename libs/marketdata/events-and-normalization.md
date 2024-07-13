# Market-data events and normalization submodule plan

Define immutable normalized trade, quote, book snapshot/delta, L3 order add/modify/delete, auction, indicative price, mark/index price, funding rate, open interest, liquidation, bar, market-status, option observation, extensible news/event and chain events. Fields use permanent IDs, four timestamp domains, exact price/quantity where authoritative, source sequence and provenance. Bars are explicitly derived facts, never the foundational market model.

Adapter normalization validates finite ranges, side, price/quantity increments, timestamps, duplicates, ordering, snapshot lineage, and required provider fields before publishing. Invalid input is rejected/quarantined with metrics; adapters cannot manufacture silent defaults.

Schemas are versioned and have canonical journal/fixture encodings. Tests use captured venue/provider payloads plus malformed/fuzzed data and prove mapping, units, sequence, and error classification. Completion requires no external JSON/FIX/RPC type beyond an adapter boundary.

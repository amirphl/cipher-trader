# `aggregation` library plan

## Responsibility

Own generic stateful/stateless event aggregation and derived-data emission. Time bars are one implementation alongside tick, volume, dollar, imbalance and volatility bars.

## Contract

An aggregator declares accepted event schemas, state/checkpoint schema, boundary policy, late/correction behavior and output schema/version. Batch and streaming execution share the same semantic kernel and produce lineage linking raw dataset, reference catalog and configuration.

## Verification

Test empty intervals, threshold crossings, restart boundaries, late events, corrections, multiple instruments and calendar edges. Completion requires streaming/batch parity and no candle-specific assumption in the generic interface.

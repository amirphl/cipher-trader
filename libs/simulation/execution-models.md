# Simulated execution models submodule plan

Define ideal, candle-path, top-of-book, order-book, and later RFQ fill models; fixed/volume/impact slippage; fixed/distribution/historical latency; exact fee schedules; and order priority/partial-fill rules. Each model publishes name, version, required data, parameters, and determinism guarantees.

Intrabar path and opening-gap rules are explicit and configurable. Stop trigger, limit improvement, market-order price, conflicting order, OCO/protective sibling, reduce-only, and cancel/fill race semantics must reproduce accepted Jesse fixtures before alternative realism models are introduced.

Tests compare model facts with OMS/ledger results across spot and derivatives, gaps, low liquidity, partial fills, pipeline-generated bars, and route-order changes. Accelerated batches are differential-tested against the canonical event path.

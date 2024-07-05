# Bar and derived-aggregation semantics

Status: normative implementation contract, version 1. Bars are derived facts with immutable lineage.

## Input and identity

Every bar identifies source dataset/feed, instrument, venue/source set, source event range, source watermark and quality, calendar, aggregator/version/parameters, schema version, reference catalog, and correction lineage. Exact price and quantity fields use source-validated domain types; analytical VWAP or derived statistics follow numerical semantics.

A source bar imported directly is labeled `SourceProvided`. An internally aggregated bar is labeled `Derived`. One cannot silently replace the other.

## Time bars

A time bar covers the half-open interval `[start, end)`. Calendar alignment determines start/end, including overnight sessions, breaks, holidays, DST folds/gaps, early closes, and 24/7 markets. The source timestamp field used for bucketing is explicit; receive time is never substituted without a named normalization policy.

Events are ordered by event-ordering semantics. Open is the first eligible trade/price, close the last, high the maximum, low the minimum, and volume the exact sum of eligible quantities under the instrument's volume convention. Count and VWAP are optional declared fields. Invalid or quarantined inputs follow the quality policy rather than entering silently.

A forming bar may update as facts arrive. A completed bar becomes eligible only after the closing watermark proves all facts through `end` are available and the bar's dispatch stage runs. Strategies consuming completed bars cannot observe the close before that boundary. Forming-bar subscriptions have distinct callback semantics and correction policy.

No bar is emitted for an empty bucket unless a configured imputation model creates a synthetic bar. Synthetic/imputed bars identify their model and cannot masquerade as observed market activity.

## Higher timeframes and non-time bars

Higher-timeframe bars consume eligible lower-level source events or compatible completed bars under a declared aggregation path. The two paths must produce identical outputs for the same input/version. A higher-timeframe bar completes only after all constituent buckets and source watermarks complete.

Tick, volume, dollar, imbalance, and volatility bars declare threshold, initialization/warmup, crossing, residual, reset, session, and multi-instrument policies. A threshold-crossing event belongs to exactly one output according to the aggregator version. State snapshots include partial accumulators and last source cursor.

## Late facts and corrections

Before closure, a fact updates the forming bar. After closure, a late/corrected fact creates a new bar revision linked to the replaced revision and original availability boundary. Live downstream consumers receive a correction event; past callbacks are not retracted. Accounting or execution effects caused by the correction follow their owning correction/reconciliation policy.

Historical batch aggregation over an immutable corrected dataset creates a new derived dataset version. It does not mutate the previously published version. Cache identity includes source, watermark/correction semantics, calendar, reference data, aggregator, and numerical mode.

## Warmup and gaps

Warmup is the minimum safe start after all required trading/data subscriptions have enough observed history for their feature graphs. It uses calendars and actual availability, not fixed array lengths. Missing warmup data reports per-source deficits and fails or degrades only under explicit configuration.

Observed gaps remain gaps. A trading-session closure and an unexpected missing-data interval have different quality causes. Aggregation never fills continuous minutes by default.

## Batch/stream/restart parity

Streaming and batch aggregators produce identical completed revisions for identical ordered inputs. Restart from checkpoint equals uninterrupted execution. Accelerated execution cannot pre-publish a bar from future rows or omit an empty/quality observation required by the contract.

Conformance fixtures cover empty intervals, partial final buckets, duplicate and late facts, corrections, zero volume, exact high/low bounds, multiple price sources, sparse instruments, DST/holidays, opening gaps, forming versus completed callbacks, all bar families, restart boundaries, and cache invalidation.

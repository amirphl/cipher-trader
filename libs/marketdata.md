# `marketdata` library plan

## Responsibility

Own tick-first normalized market facts, subscriptions and bounded market-state views. `orderbook` owns L1/L2/L3 reconstruction, `aggregation` owns all bar derivation and `data_quality` owns validation findings; market data composes their contracts without duplicating them. `alternative_data` owns bitemporal fundamentals, estimates, macro/news/sentiment, borrow and on-chain observations, including publication versus availability time and revision-safe point-in-time research.

## Contracts

Every event includes permanent instrument/venue/source identity, applicable four timestamp domains, sequence metadata and quality flags. Families include trades, quotes, book/L3 facts, auctions, indicative/mark/index prices, funding, open interest, liquidations and extension points for news/chain events. Bars specify derivation lineage and Candle remains only a legacy DTO alias.

## Aggregation and sparse time

Aggregation is clock/calendar aligned and consumes only observed events. Empty market intervals remain absent unless an explicit imputation policy creates synthetic bars. Forming and completed bars are distinct. Same-time source updates are exposed atomically before eligible strategy callbacks, covering Jesse's sparse and multi-route regressions without separate dense/sparse engines.

## Storage shape and performance

Hot research series use compact native structure-of-arrays with timestamps and numeric columns; live state uses bounded windows and validated books. Arrow/Parquet/DuckDB types remain in storage adapters. simd-json payload objects remain in venue adapters.

## Migration and proof

Cover Jesse Candle, Trade, Ticker, Orderbook, dynamic array, candle service, custom import, historical contracts, catalogs, warmup, generated timeframes, and data routes. Tests cover snapshots/deltas, duplicates/gaps/out-of-order data, forming bars, aggregation across holidays/DST, bounded history, source quality, and backtest look-ahead prevention.

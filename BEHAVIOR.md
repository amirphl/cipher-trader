# Observed behavior

## `TestOnClosePosition` version 1

The fixture runs Sandbox futures on BTC-USDT with one-minute candles, cross leverage 1, zero fees, and a starting wallet balance of 10000. The input contains 99 candles beginning at `1609459200000` with close prices 1 through 99. All six candle columns, including the randomly generated volumes, are persisted and reused.

The strategy enters long when the price is 10:

- A market buy for quantity 1 is created and executed at price 10 at `1609459800000`.
- Opening the position installs a take-profit limit sell for quantity 1 at price 12.
- The reduce-only sell is executed at `1609459920000`, 120 seconds after entry.
- The closed long trade has entry price 10, exit price 12, quantity 1, size 10, fee 0, PnL 2, and PnL percentage 20.
- The final wallet balance is 10002 and the position is flat.
- The open-order collection is empty; the executed entry and exit orders are retained on the closed trade.

The strategy emits no custom-data observations or chart annotations. The fixture therefore establishes empty behavior for those surfaces rather than providing non-empty examples.

## Normalization

Fixture decimals are canonical strings rather than binary-float serializations. Timestamps use integer milliseconds in the exchange-event domain. Normalized order and trade records use allowlisted trading fields and omit random identifiers. Canonical JSON uses sorted keys, two-space indentation, and a trailing newline.

## Reproduction

`manifest.json` binds `candles.json`, `config.json`, and `expected.json` with SHA-256 and records the exact reference commit, Python version, platform, and resolved dependencies. Run `tools/cipher_oracle.py verify` with a compatible interpreter and the pinned clean reference checkout. Two consecutive verifications must return the same hashes and leave all four fixture files byte-identical. A mismatch is an investigation input, never permission to overwrite expected output automatically.

# Assets and currencies submodule plan

Define AssetId, CurrencyId, token/fiat/commodity/equity reference metadata, decimal precision, network identity for tokens, and currency roles in trade/settlement/reporting. Codes and symbols are aliases, not identity; ambiguous assets across networks cannot collide.

Currency metadata includes minor-unit/accounting scale without assuming fiat conventions. Token metadata distinguishes chain and contract address with checksum validation. Conversion pairs are instruments, not implicit string splits.

Migrate Jesse base/quote helpers and one-quote-currency assumptions into catalog lookup. Tests cover aliases, renamed assets, multi-network symbols, unknown metadata, precision, canonical formatting, and catalog evolution. Completion enables portfolios with USD, EUR, BTC, USDT, ETH, and arbitrary settlement/reporting combinations.

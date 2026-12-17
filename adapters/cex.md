# Centralized exchange adapter family plan

## Scope

Provide common composition for CEX REST/WebSocket transports, authentication hooks, market/account subscriptions, symbol/catalog discovery, time synchronization, rate limits, request/error normalization, precision filters, order commands, and reconciliation queries.

## Boundaries

Shared code contains protocol-neutral mechanics only. Each venue owns endpoints, payload parsers, signatures, sequences, capability values, error mapping, and product variants. simd-json parses hot payloads directly into normalized facts; serde_json is reserved for low-volume generation/control data. Tokio/reqwest/tokio-tungstenite/rustls provide transport.

## Certification

Implement one production-quality venue first, then use a second to validate abstractions. Required evidence includes instrument catalog, snapshot/delta recovery, public/account reconnect, order/fill lifecycle, idempotent client IDs, cancel/fill races, balances/positions, clock drift, rate limits, precision, reconciliation, testnet/sandbox, soak, and redaction.

## Legacy coverage

Jesse includes historical/import drivers for Apex, Binance, Bitfinex, Bybit, Coinbase, Gate, Hyperliquid, Kraken, KuCoin, and Lighter. Their plans preserve importer behavior first; live execution parity additionally requires the wider Jesse live ecosystem to be frozen and audited.

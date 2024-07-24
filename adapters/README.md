# Adapter implementation plans

Adapters translate external venue/provider/protocol/notification contracts into internal ports. They validate and normalize input, advertise capabilities, own network/protocol state, and emit immutable facts. They never own authoritative orders, positions, balances, ledger entries, risk decisions, or session state.

Adapter families are CEX, FX, DEX, historical/market-data providers, bitemporal alternative-data providers, and notifications. Each adapter keeps captured fixtures, protocol/version notes, rate limits, clock/sequence semantics, precision and error maps, credential schema, reconciliation support, observability, and certification status. Alternative-data adapters additionally preserve publication, availability, revision, entity mapping and licensing semantics.

Support levels are independent: catalog, historical data, live market data, paper/shadow, and live execution. A historical importer does not imply certified live trading. Every adapter starts disabled until its contract, fault, fuzz, reconciliation, sandbox/testnet, and operator-runbook gates pass.

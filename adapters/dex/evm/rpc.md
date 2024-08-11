# EVM RPC submodule plan

Own JSON-RPC endpoint pools, typed requests/responses, batching where safe, deadlines, retries, provider health/lag, chain-ID verification, head subscriptions, and normalization of blocks/logs/receipts/calls/fee data. RPC providers are untrusted and may be inconsistent.

Critical reads declare confirmation/block tag and optional multi-provider cross-check/quorum. Responses enforce size, hex quantity, address/hash, array, and nesting bounds before conversion to checked types. simd-json remains internal; raw responses are sanitized before diagnostic retention.

Tests use local/fault RPC servers for malformed hex, wrong chain, stale or divergent heads, missing/duplicate logs, pagination, batch partial failure, rate limits, disconnect, and cancellation. Fuzz all response families. No RPC fact becomes final execution without receipt/log/finality validation.

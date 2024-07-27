# Concentrated-liquidity AMM protocol plan

Model versioned factory/router/quoter/pool contracts, fee tiers, ticks, sqrt-price and liquidity state, exact-input/output single/multi-hop routes, tick crossing, price limits, slippage/deadline, allowance/permit, calldata, and event decoding.

Use checked fixed/integer math that matches deployed contract semantics; generic floating AMM approximations are unacceptable for transaction construction. Quote state is pinned to a block and includes all accessed pool/tick data or a validated quoter result with independent bounds.

Tests use official math vectors and local forks across decimals, fee tiers, tick boundaries, low/zero liquidity, multi-hop, exact input/output, stale quotes, malicious targets, revert, gas, receipt/log validation, finality, and reorg. Contract/version allowlists gate live use.

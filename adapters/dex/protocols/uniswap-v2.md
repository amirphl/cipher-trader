# Constant-product AMM protocol plan

Model versioned factory/router/pair contracts, token ordering/reserves, fee, exact-input/output quote math, multi-hop paths, price impact, slippage minimum/maximum, deadline, allowance/permit policy, calldata construction, and swap-log decoding.

Pool state is block-pinned and quote provenance records chain/block/contracts/path. Checked integer math matches on-chain rounding exactly. Fee-on-transfer, rebasing, callbacks, nonstandard ERC-20 behavior, and unsupported routers are denied unless a dedicated reviewed capability exists.

Tests use published/on-chain vectors and local forks for token decimals, reserve extremes, multi-hop, rounding, stale state, front-run price movement, insufficient output/input, allowance, malicious tokens/router, receipt validation, gas, finality, and reorg.

# AMM and aggregator adapter plan

Define protocol ports for pool discovery/state, quote exact-input/exact-output, route/path, price impact, fees, slippage limit, deadline, calldata construction, allowance/permit, and decoded swap outcome. Protocol math and contract versions are explicit.

Initial candidates are one Uniswap version or equivalent on one chain. Constant-product and concentrated-liquidity mechanisms remain distinct. Aggregators add route provenance, target/spender allowlists, response validation, and independent output/minimum checks; a remote quote is never trusted blindly.

Tests use official/independent vectors, forked chain state, multi-hop/token decimals, low liquidity, fee tiers/ticks, stale quote, price movement, revert, fee-on-transfer/unsupported token policies, malicious target/calldata, gas, finality, and reorg. Live allowlists and maximum approvals default conservatively.

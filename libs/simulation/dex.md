# DEX-native simulation submodule plan

Model DEX execution separately from order-book fills: AMM/pool state, concentrated-liquidity ranges, block time, mempool delay, transaction ordering, gas, slippage bounds, failed costs, reorgs, route splitting, MEV and sandwich risk.

Inputs are versioned chain/pool datasets and transaction/latency policies. Outputs are transaction lifecycle, asset/accounting and cost events compatible with the common engine. Forked-chain reference scenarios validate quotes, state transitions, reverts, reorg rollback and adversarial ordering. Full calibrated microstructure is P2.

# Blockchain simulation submodule plan

Model blocks, mempool visibility, gas/base/priority fees, nonce ordering, transaction construction/broadcast latency, replacement, inclusion, revert, confirmations/finality, and reorganization. AMM protocol models consume explicit pool state and produce swaps/fees/price impact.

Chain and protocol versions, fork rules, RPC/source assumptions, MEV/private relay behavior, and random seeds are pinned. Reorgs reverse provisional execution/accounting through facts rather than mutating history. Token units use checked 256-bit arithmetic within this boundary.

Tests cover nonce gaps/conflicts, underpriced replacement, out-of-gas/revert, deadline/slippage failures, fee-on-transfer or unsupported tokens by policy, multi-hop routes, deep reorg, and deterministic replay. Live DEX certification requires model-versus-testnet comparison.

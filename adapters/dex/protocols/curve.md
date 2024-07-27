# Curve-like AMM protocol plan

Treat stable-swap pools as a separate future protocol family with pool/registry/version discovery, coin ordering, amplification and fee parameters, underlying/wrapped assets, quote math or validated calls, slippage/deadline, approvals, calldata, and event decoding.

Do not generalize from one deployment: implementations and registries vary by chain/pool generation. Live support requires an explicit allowlist and contract/version-specific adapter. Integer rounding and dynamic fee behavior must match the deployed contracts selected for the pilot.

Tests use protocol vectors and local forks for balanced/imbalanced pools, decimal differences, wrapped/underlying routes, metapools where supported, stale state, admin parameter changes, revert, malicious registry/target, gas, receipt validation, finality, and reorg.

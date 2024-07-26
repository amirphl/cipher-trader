# EVM gas and fee submodule plan

Estimate gas limit and legacy/EIP-1559 fees from RPC, protocol simulation, configured bounds, urgency, and replacement state. Estimates carry block/source/time/quality and never bypass configured maximum total fee or price-impact risk.

Policy distinguishes quote, transaction construction, pre-sign validation, replacement bump, and accounting of actual receipt usage. Failure modes include estimate revert, provider outlier, base-fee movement, insufficient native token, out-of-gas, and private-relay rules.

Tests cover known fee histories, multiple-provider disagreement, cap/floor/rounding, replacement bump constraints, total-cost accounting, stale estimates, revert/out-of-gas, and deterministic simulation. Native gas asset reservations post through accounting before transmission.

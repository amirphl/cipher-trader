# Fill and queue-model submodule plan

Implement the normative eligibility/priority rules for OHLC, trade, L2 and L3 inputs. Queue models declare assumptions about hidden liquidity, cancellations, self volume and tie breaking; probabilistic choices use addressable RNG.

Every decision emits an explanation with observed evidence and model state. Golden exchange-like scenarios and invariant tests cover no overfill, price bounds, quantity conservation and deterministic restart.

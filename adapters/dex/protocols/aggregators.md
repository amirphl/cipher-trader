# DEX aggregator protocol plan

Normalize aggregator quote/route responses into explicit path, input/output, fees, price impact, gas estimate, target, spender, value, calldata, validity/deadline, and provenance. Remote responses are advice, never trusted executable authority.

Validate HTTPS/auth, chain/tokens/amounts, target and spender allowlists, decoded calldata selector/arguments, recipient, minimum output or maximum input, approvals/permit, value, gas, and independent quote bounds before signer submission. A provider cannot request arbitrary calls.

Tests use captured and malicious responses for swapped tokens/recipient, inflated approvals/value/gas, unknown target/selector, calldata mismatch, stale route, partial routes, API errors/rate limits, revert, receipt/log mismatch, and reorg. Each aggregator receives separate certification and kill switch.

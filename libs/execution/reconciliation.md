# Execution reconciliation submodule plan

Expose a venue-adapter reconciliation contract that compares local open/recent terminal orders, positions, balances, fills/executions, funding and cursors with a bounded venue snapshot after startup, reconnect, sequence gap, timeout ambiguity and periodic checks. Reconciliation runs before exposure-increasing trading resumes.

Classify each difference as `Expected`, `Recoverable`, `Unsafe` or `Unknown`, with detailed kinds for unknown/missing orders, missing/duplicate fills, quantity/status mismatch, balance/position/funding mismatch, stale cancel and ambiguous submission. Policies may import, cancel, correct through new events/ledger reversals, require operator action or halt; they never mutate history silently. Automatic resume is permitted only for an explicitly safe report.

Use stable client IDs and venue pagination/cursors. Every decision is journaled and audited. Tests inject each discrepancy, repeat reconciliation for idempotence, crash during repair, and prove no duplicate logical orders or postings. Adapter contract tests must show sufficient venue queries before live certification.

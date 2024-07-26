# EVM chain state and reorganization submodule plan

Track canonical head candidates, parent linkage, finalized/safe blocks where available, confirmation policy, relevant logs/receipts, and reorganization detection. Persist sufficient ancestry/cursors for restart without treating one RPC response as authoritative truth.

On reorg, emit block/transaction removal facts in reverse dependency order, then apply replacement canonical facts. Portfolio/accounting changes reverse through linked events/postings; history is not mutated. Deep reorg beyond retained ancestry enters fail-closed reconciliation.

Tests generate forks of varying depth, provider disagreement, missing parents, delayed finality, duplicate heads/logs, restart mid-reorg, and transactions moving from mined to pending/replaced/reverted. New exposure can be blocked independently of continued chain observation.

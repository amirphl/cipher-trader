# Session scaling and deterministic partitioning plan

## Default ownership

One session has one authoritative writer for strategy-visible state, OMS, portfolio allocation, ledger, and risk. This remains the default because it gives deterministic ordering and simple recovery. I/O, parsing, persistence, and reporting stay outside the writer.

## Capacity qualification

Before adding internal concurrency, measure single-writer capacity for the target instrument mix, book depth, feature graph, callback cost, order rate, and watermark skew. Qualification includes multi-instrument portfolio strategies and global risk, not just independent single-symbol sessions. A documented capacity limit with backpressure is preferable to unmeasured semantic complexity.

## Permitted staged offload

Pure or independently owned work can move outside the writer when its output enters through the same sequenced immutable boundary:

- Parsing and source normalization in adapter workers.
- Independent book reconstruction per feed/book owner with gap health attached.
- Pure feature nodes over immutable input snapshots, with deterministic reduction and cache identity.
- Read-only valuation or scenario calculations over a pinned boundary.
- Journal, snapshot, API, reporting, and notification serialization outside authoritative state mutation.

The writer validates provenance and applies results in canonical order. Speculative computation cannot publish early, mutate session state, or consume unaddressable random streams.

## Partitioning model when measurement requires it

A large logical session may be decomposed into deterministic shards only under an approved ADR. Shards are assigned by account/instrument dependency graph, not arbitrary round-robin load. Cross-shard dependencies and multi-leg/account-wide risk are explicit inputs to a coordinating boundary.

The coordinator owns cross-shard watermark closure, portfolio capital/margin reservations, cross-strategy netting, multi-leg atomicity policy, and global risk. Shards cannot independently spend the same reservation. Snapshot/journal formats capture the global boundary and every shard cursor so recovery has one logical consistency point.

No design introduces mutable shared portfolio/order maps or unbounded locking. Deterministic message exchange, stable shard IDs, fixed reduction order, and backpressure are mandatory. Different shard counts must produce identical exact results for the same logical manifest or the topology becomes a declared semantic incompatibility and cannot be used for parity-certified research.

## Scaling across sessions and research

Independent sessions and research trials remain the preferred scale-out unit. The scheduler uses CPU/NUMA/data-locality and memory/disk/network budgets to avoid oversubscription. Remote execution references immutable artifacts and content hashes and returns topology-independent deterministic results.

## Proof obligations

Benchmarks compare throughput, p99.99 tails, memory, cross-shard traffic, recovery, and overload with the single-writer baseline. Differential/property tests permute shard placement, worker counts, source registration, and batches. Chaos tests kill every shard/coordinator durability boundary and prove one recoverable logical session without duplicate orders or postings.

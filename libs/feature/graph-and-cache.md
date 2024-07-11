# Feature graph and cache submodule plan

Build immutable DAG descriptions, canonical node hashes, dependency/topological plans and cache manifests. Cache artifacts are content addressed and never keyed only by a human-readable feature name.

The scheduler may fuse or parallelize pure nodes while preserving stateful boundaries and resource quotas. Partial caches record partition coverage and quality. Tests prove equivalent graphs share work, meaningful changes invalidate results and corrupted/incomplete cache entries are rejected.

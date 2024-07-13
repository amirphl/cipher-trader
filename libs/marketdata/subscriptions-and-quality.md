# Subscriptions and quality-integration submodule plan

Define session market-data subscriptions by instrument, venue/source, event kind, depth/timeframe, warmup, and freshness policy. Strategy scopes and data-only subscriptions share the mechanism; one pair may feed multiple strategies without duplicate mutable storage.

The dedicated `libs/data_quality` library owns validation rules, findings and dataset quality reports. Market data applies those findings to subscription/feed health and routes book gaps to `libs/orderbook`. Policies decide reject, quarantine, derive a marked correction, use degraded or stop exposure. Repair never erases the original fact or quality record.

Migrate historical contract quality summaries, route/data-route validation, provider capabilities, and import progress. Tests cover subscription merging, capability mismatch, atomic activation, reconnect replay, stale thresholds, quality rollups, and deterministic use of corrected datasets.

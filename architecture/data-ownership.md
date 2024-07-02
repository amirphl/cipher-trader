# Data ownership and concurrency plan

## Ownership model

A session object owns market/book state, incremental feature/indicator state, strategies, target/allocation/netting state, execution algorithms, OMS state, positions, valuation boundary, ledger, risk/scenario snapshots, model versions, clocks/timers and session-local caches. These objects live and die together. Reference data, datasets and configuration are immutable versioned snapshots; reconfiguration names safe fields and an activation boundary.

Network and protocol workers own sockets and parser buffers. They publish immutable normalized events and never retain pointers into session-owned state. Persistence workers own database connections and receive immutable write batches. API request handlers own request DTOs and communicate with sessions through commands and snapshots.

## Concurrency model

One execution thread is the only writer for each session. Cross-thread communication uses bounded queues whose typed policy is block, drop-oldest/newest, coalesce, disconnect-and-recover or fatal. Market-data overload may coalesce only event kinds whose semantics permit it; execution/account events must never be dropped and book loss creates a gap/rebuild. Capacity, high-water and loss evidence are observable.

Research scales through quota-managed worker processes and explicit experiment/trial/symbol/kernel parallel layers. Shared read-only Arrow/memory-mapped data pages may be used, but mutable strategy, cursor, portfolio and feature state remain isolated. Addressable RNG eliminates scheduler-dependent streams; process results return through versioned IPC schemas.

## Memory model

Domain values prefer direct ownership and values. Unique ownership is the default for runtime services; shared ownership requires an explicit lifetime argument. Views and spans are short-lived and cannot escape their owner. Hot/cold fields are separated where measured; hot arrays use structure-of-arrays, dense IDs, flat containers, arenas/pools and bounded/preallocated buffers. Allocation/cache budgets and optional allocator/NUMA changes require benchmark evidence.

## Cache rules

Caches state their owner, key, invalidation trigger, maximum size, and determinism impact. No cache may depend on hidden global mode state. Indicator or candle caches must account for mutable/forming candles and pipeline transformations; the legacy performance report shows why cross-call carry-state caching is unsafe without airtight invalidation.

## Shutdown

Shutdown is a session command. The session stops accepting exposure-increasing intents, drains or classifies queued execution events, cancels or preserves venue orders according to policy, writes the required snapshot/journal boundary, publishes terminal state, and then releases resources. Forced termination records incomplete durability and mandates reconciliation.

## Completion criteria

ThreadSanitizer passes supported scenarios; state mutation paths can be enumerated; queue capacity and overflow behavior are configured and observable; session teardown leaves no adapter callback targeting freed memory; repeated in-process tests show no state contamination.

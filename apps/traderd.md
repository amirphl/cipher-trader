# `traderd` application plan

## Scope

Host one or more isolated real-time trading sessions in live, paper or shadow mode. Compose protocol/transport adapters, canonical engine, strategy host, portfolio construction/allocation/netting, execution algorithms, order management, portfolio/valuation, accounting, actual/scenario risk/independent kill switch, signed model/routing activation records, journal/snapshots and asynchronous observability. Optional recording may be embedded or delegated to `recorderd`.

## Session supervision

The process supervisor validates immutable session configuration and independently versioned SDK/plugin/model/schema contracts, allocates one authoritative state-writer thread per active session, attaches typed bounded channels and publishes health snapshots to the control plane. Adapter I/O runs asynchronously outside session state. Strategies can run trusted in-process or isolated behind the same SDK. A session/strategy crash is contained and reported; the independent safety path remains able to stop/cancel exposure. Failover requires the external fencing epoch and reconciliation workflow in `architecture/high-availability-and-disaster-recovery.md`.

## Safety lifecycle

Startup begins in recovery/read-only state. Journal and snapshot recovery precede venue reconciliation. Order transmission is enabled only after account, order, balance, market-data, clock, risk, and durability health gates pass. Shutdown rejects new exposure, resolves or records pending commands, applies configured cancel/flatten behavior, writes a terminal durability boundary, and exits with explicit status.

Paper mode consumes live data but uses simulation. Shadow consumes live market/position/balance state, produces hypothetical orders/fills through a non-transmitting composition and can A/B multiple candidates against production. All modes obey the same trading semantics. The hot path contains no DB/filesystem/cache/JSON work or blocking locks and targets zero post-warmup allocations under the low-latency profile.

## Dependencies and exclusions

The executable may link selected adapters and outer infrastructure, but the dashboard, Drogon controllers, research schedulers, Python interpreter, and training frameworks are excluded. Local control uses authenticated IPC or a minimal service endpoint with mTLS/token policy.

## Verification

End-to-end tests cover reconnect/reconcile, stale streams, journal outage, database outage, bounded queues, strategy timeout, adapter crash, clock drift, graceful and forced restart, strict versus low-latency durability, and no-trade shadow operation. Release requires soak tests and a one-venue pilot with recorded reconciliation evidence.

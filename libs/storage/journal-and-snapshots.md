# Journal and snapshot storage-adapter compatibility plan

The dedicated `libs/journal` library owns record/envelope, schema-evolution and append semantics. This storage submodule implements journal segment and snapshot blob persistence over filesystem/object-store backends and preserves the existing storage-facing plan during extraction. Strict mode requires durable intent before send; low-latency mode makes asynchronous exposure explicit.

Snapshots atomically capture session-owned OMS, target/allocation/netting and virtual-fill attribution, execution algorithms/children, portfolio, ledger indexes, actual/scenario risk, model/routing artifact versions, timers, market/account/source-watermark cursors, config/catalog/plugin versions, random state where necessary, and last journal sequence. They are accelerators, not the source of venue truth.

Specify backend rotation, fsync/atomic-rename policy, torn-tail recovery, encryption, retention and migration without redefining journal format. Fault tests crash before/after every write/rename/fsync boundary, corrupt records/snapshots, replay duplicates, and prove recovered canonical state plus mandatory venue reconciliation.

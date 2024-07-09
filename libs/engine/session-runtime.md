# Session runtime submodule plan

Own construction, lifecycle state machine, single-writer loop, domain service ownership, dispatch stages, callback containment, observer snapshots, cancellation, and shutdown. Sessions are independent and cannot discover each other through globals.

Lifecycle states cover created, validating, recovering, reconciling, ready, running, exposure-paused, stopping, stopped, failed, and terminated with validated transitions. Session configuration/catalog/plugins/seeds are pinned. Derived events are queued through named stages to prevent reentrant mutation.

Migrate global app/store reset behavior, route initialization, mode detection, termination hooks, process cancellation, and session status persistence into explicit services. Tests cover repeated in-process runs, concurrent sessions, callback exceptions, pause/resume, graceful/forced stop, observer consistency, and cleanup without stale drivers or caches.

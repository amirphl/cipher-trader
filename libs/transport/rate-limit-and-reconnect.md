# Rate limiting, retry, and reconnect submodule plan

Define token/leaky bucket and server-header-aware limiters by venue endpoint class, account/API key, and connection. Requests reserve capacity before send; priorities protect cancel/reconciliation over low-value polling. Queue sizes and wait deadlines are bounded.

Retry policy considers method/operation idempotency, stable client IDs, response status/error class, retry-after, exponential backoff with jitter, and total deadline. Ambiguous order submission never receives a blind retry; it enters reconciliation. WebSocket reconnect triggers sequence recovery and account/order reconciliation as appropriate.

Use simulated time in tests for exact schedules, fairness, bursts, clock changes, 429/5xx/network failures, priority starvation, shutdown, and reconnect storms. Adapter plans supply endpoint weights and venue-specific reset semantics.

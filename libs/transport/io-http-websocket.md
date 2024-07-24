# Async I/O, HTTP, and WebSocket submodule plan

Own Boost.Asio execution contexts, strands where needed, cancellation, DNS/TCP/TLS composition, Beast HTTP connection pools and WebSocket sessions, streaming bodies, compression limits, and orderly shutdown. I/O callbacks publish adapter facts; they do not mutate sessions.

HTTP operations declare timeout budget, maximum body, idempotency/retry class, rate-limit bucket, and correlation. WebSockets declare authentication, heartbeat, subscriptions, snapshot/delta sequence, reconnect, resubscribe, and slow-consumer/backpressure policy.

Tests use local deterministic servers/fault proxies for partial/malformed frames, slow responses, disconnects, ping/pong failure, TLS verification, DNS rotation, cancellation races, decompression bombs, and shutdown. Metrics expose each phase without secret headers.

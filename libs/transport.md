# `transport` library plan

## Responsibility

Provide reusable asynchronous delivery primitives: I/O runtime ownership, DNS/TCP/TLS, connection pools, proxies where approved, deadlines/cancellation, reconnect, rate limiting, streaming, bounded message transport and backpressure. `protocols` owns HTTP/WebSocket/FIX/EVM/binary framing and codecs.

## Stack

Boost.Asio supplies asynchronous execution/timers and OpenSSL supplies TLS. Beast and QuickFIX live behind the relevant protocol adapters; Drogon is confined to `apid`. In-process and Unix-socket message transports are initial implementations; optional Aeron remains P2 and non-transitive.

## Contracts

Requests declare method, endpoint class, timeout budget, idempotency/retry class, rate-limit bucket, correlation, maximum response size, and cancellation. Retries honor operation safety, server guidance, jittered backoff, clock drift, and circuit state. WebSocket flows define handshake/auth, heartbeat, subscription replay, sequence recovery, backpressure, and reconnect reconciliation triggers.

## Security and observability

Validate certificates/hosts, supported TLS policy, payload/header limits, decompression limits, redirect policy, proxy trust, and sensitive-header redaction. Expose DNS/connect/TLS/request/first-byte/complete timings and reconnect/rate-limit metrics without leaking secrets.

## Verification

Use deterministic fake servers and fault proxies for partial frames, malformed HTTP/WS, slowloris, disconnects, TLS failures, DNS changes, rate limits, compressed bombs, cancellation races, and shutdown. Fuzz frame and header handling. No callback may mutate session state directly.

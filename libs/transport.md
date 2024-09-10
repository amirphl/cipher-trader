# `transport` library plan

## Responsibility

Provide reusable asynchronous delivery primitives: Tokio runtime ownership, DNS/TCP/TLS, connection pools, proxies where approved, deadlines/cancellation, reconnect, rate limiting, streaming, bounded message transport, and backpressure. `protocols` owns HTTP/WebSocket/FIX/EVM/binary framing and codecs.

## Stack

Tokio supplies asynchronous execution and timers, rustls supplies TLS, reqwest supplies HTTP client policy, and tokio-tungstenite supplies outbound WebSocket streams. Axum is confined to `apid`. FIX uses a reviewed Rust implementation or an approved native QuickFIX adapter behind Rust ownership boundaries. In-process and Unix-socket message transports are initial implementations; optional Aeron remains P2 and non-transitive.

## Contracts

Requests declare method, endpoint class, timeout budget, idempotency/retry class, rate-limit bucket, correlation, maximum response size, and cancellation. Retries honor operation safety, server guidance, jittered backoff, clock drift, and circuit state. WebSocket flows define handshake/auth, heartbeat, subscription replay, sequence recovery, backpressure, and reconnect reconciliation triggers.

## Security and observability

Validate certificates/hosts, supported TLS policy, payload/header limits, decompression limits, redirect policy, proxy trust, and sensitive-header redaction. Expose DNS/connect/TLS/request/first-byte/complete timings and reconnect/rate-limit metrics without leaking secrets.

## Verification

Use deterministic fake servers and fault proxies for partial frames, malformed HTTP/WS, slowloris, disconnects, TLS failures, DNS changes, rate limits, compression bombs, cancellation races, and shutdown. Fuzz frame and header handling. No callback may mutate session state directly.

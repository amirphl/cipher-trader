# Transport I/O, HTTP, and WebSocket submodule plan

Own Tokio runtime execution, task cancellation, DNS/TCP/TLS composition, reqwest HTTP connection pools, tokio-tungstenite WebSocket sessions, streaming bodies, compression limits, and orderly shutdown. I/O callbacks publish adapter facts; they do not mutate sessions directly.

Define connection/operation IDs, bounded buffers, backpressure, write fairness, ping/pong/heartbeat, close handshake, TLS policy, redirect/proxy rules, and maximum header/body/frame sizes. Reconnect emits a recovery requirement instead of hiding gaps.

Tests use local Tokio servers for fragmented frames, malformed responses, TLS failures, slow peers, cancellation, deadline expiry, reconnect, and shutdown races. Fuzz protocol decoders through cargo-fuzz and retain minimized artifacts.

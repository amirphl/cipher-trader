# HTTP and WebSocket protocol submodule plan

Own generic framing, status/header handling, WebSocket control/data frames, compression policy and bounded payload utilities over transport ports. API and venue adapters define endpoints/messages.

Tests cover fragmentation, reconnect handoff, invalid lengths/UTF-8, compression bombs, TLS boundary errors and backpressure. No protocol callback mutates session state directly.

# Strategy runtime-mode submodule plan

Support an in-process trusted mode for minimum latency and an isolated worker mode for containment, resource quotas and future hot replacement. Both expose the same separately versioned Strategy SDK and callback semantics; isolation transport cannot add observable trading behavior beyond declared latency.

The isolated host exchanges immutable event views, intents, snapshots and health over a bounded versioned protocol. Crash, heartbeat loss and protocol violation trigger configured fail-safe actions without terminating the engine. Capability negotiation prevents a strategy from requesting unavailable market fidelity or privileges.

Verification runs the same strategy fixtures in both modes, injects crashes/timeouts/duplicates and compares outputs. In-process use is an explicit trust decision; arbitrary third-party strategies default to isolation in production policy.

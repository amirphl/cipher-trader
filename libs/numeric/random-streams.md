# Deterministic random streams compatibility plan

This existing submodule becomes a migration facade over the dedicated `libs/rng` library. It preserves session-owned access while the RNG owner defines addressable counter-based streams, frozen distribution transforms and algorithm identity. New domain code depends on `rng`, not this facade.

Cryptographic randomness for secrets/IDs is a separate auth/core service and never uses simulation PRNGs. Research descriptors record root seed, stream names, and algorithm versions. Parallel workers derive streams from stable trial/scenario identities rather than scheduling order.

Tests prove replay, addressable-index independence, cross-process/compiler results, bounds/distribution vectors, checkpoint continuation, worker-count and run-order invariance. A generator or transform change is a versioned compatibility event with regenerated fixtures, never an invisible implementation swap. Retire the facade after all consumers migrate.

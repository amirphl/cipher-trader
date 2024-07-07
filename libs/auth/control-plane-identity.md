# Control-plane identity and authorization submodule plan

Define users/service identities, secure password verifier migration, sessions/access tokens, expiration/rotation/revocation, roles, permissions, resource ownership, and mTLS identity mapping. Localhost default does not eliminate authentication for sensitive operations.

Authorize REST, WebSocket subscriptions, downloads, credential operations, live controls, portfolio rebalancing/allocation overrides, execution-algorithm controls, scenario/model approval and rollback, failover/restore, purge, plugin enablement, signer actions, and guarded test endpoints consistently. Token-in-query compatibility is narrowly scoped to legacy downloads/WS and replaced in v2 where practical. CSRF/CORS/cookie policy is explicit.

Tests cover brute-force rate limiting, malformed/expired/revoked tokens, role matrix, tenant/resource isolation, concurrent revocation, WS reconnect, download links, audit, and no timing-sensitive secret comparison. JWT is optional; opaque sessions may be preferable for revocation-sensitive local deployments.

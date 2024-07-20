# `security` library plan

## Responsibility

Own reusable secure value types, artifact/plugin trust verification and security policy primitives. `auth` owns identities/authorization and secret providers; this library owns safe handling and verification mechanics.

## Boundaries and proof

Secret values redact by default, signatures verify against configured trust roots and sensitive buffers have explicit access/lifetime policy. Algorithms come only from reviewed third-party cryptographic libraries. Tests cover formatting/serialization redaction, invalid signatures, trust rotation and least-privilege failure. No log or error path may reveal raw credentials.

# Plugin trust-policy submodule plan

Verify plugin manifest, artifact hash, signature, signer trust and revocation policy before dynamic loading. Production can require trusted signatures; development may allow unsigned plugins only through an explicit profile-visible exception.

Trust decision occurs before executing plugin code and is journaled/audited without exposing secrets. Tests cover tampering, expired/revoked/unknown signer, manifest mismatch and trust-root rotation. Signing does not replace ABI/capability validation or process isolation.

# Supply-chain security plan

Pin reproducible dependency graphs and run vulnerability, license and provenance checks for direct/transitive dependencies. Generate CycloneDX or SPDX SBOMs for each release artifact, subject to the formats approved by `third-party.md`; retain scanner databases/tool versions with results.

Release packages, checksums and provenance attestations are signed through protected CI identities. Plugin signing uses a separate trust policy. Build inputs are locked, fetched from approved sources and verified; exceptions name owner, scope and expiry.

CI fails on forbidden licenses, tampered locks/artifacts or unreviewed critical vulnerabilities. Release verification documentation enables users to validate signatures and SBOM linkage offline.

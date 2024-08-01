# Licensing and SBOM plan

Preserve Jesse's MIT license obligations and original notices for copied substantial source; behavior reimplementation still documents provenance. Maintain LICENSE, NOTICE/THIRD_PARTY_LICENSES, source/binary SBOMs, dependency and bundled-asset licenses, and generated-code provenance.

Before accepting a dependency or vendored protocol artifact, record license compatibility, redistribution/source obligations, patents/trademarks, crypto/export considerations, and transitive packages. Generated dashboard assets, model files, market-data fixtures, exchange SDKs, and captured payloads need separate provenance/license review.

CI scans dependency locks and release artifacts, fails unknown/prohibited licenses, and verifies notices/SBOM completeness. Security vulnerability handling has severity/time policy and exceptions with owner/expiry. Releases publish checksums, signatures, provenance, SBOM, and license bundle.

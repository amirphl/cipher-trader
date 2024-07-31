# Continuous integration plan

The base matrix covers Ubuntu GCC, Ubuntu Clang, macOS ARM64 Apple Clang, optional macOS x86_64, and an Arch rolling container. Jobs include format, static analysis, unit, integration, cross-mode parity, state-machine generation, statistical validation, ASan, UBSan, targeted TSan, fuzz smoke, dependency vulnerability/license/SBOM, artifact signature, package/install, benchmark regression, and release build.

Fast pull-request gates run formatting, compile, unit, targeted integration/parity, schema/ABI compatibility and dependency graph checks. Changed-area routing adds adapter/schema/plugin/security, portfolio/execution, scenario-risk/model-governance, data-platform/frontend and durability/failover suites. Nightly runs full parity, sanitizers, fuzz campaigns, large benchmarks, migration/recovery/backup-restore chaos, compaction/object-store faults, real-data calibration checks and sidecar contracts. Release candidates run the complete matrix, browser/operator workflows and extended soak.

Artifacts include test reports, minimized fuzz failures, parity diffs, benchmark results, dependency graph, SBOM, packages, build provenance, and sanitized logs. Flaky retries are measured and quarantining requires owner/expiry; a failed correctness/security gate cannot be waived by an automatic retry.

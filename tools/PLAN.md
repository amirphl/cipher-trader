# Developer and migration tools plan

Tools are explicit operator/developer utilities, not runtime dependencies. Planned tools validate prerequisites without mutating the OS, inspect dependency/license/SBOM state, generate/check manifests and schemas, extract Jesse fixtures, run parity/mode-drift and real-execution calibration diffs, inspect journals/snapshots/watermarks/allocation/algorithm state, build redacted replay bundles, migrate/import legacy data, validate bitemporal alternative data, inspect/compact datasets and object-store manifests, verify backups/restore/RTO/RPO and fencing state, manage signed model/routing artifacts, benchmark/profile, and diagnose installations.

Every tool has dry-run where mutation/destruction is possible, explicit input/output roots, machine-readable output, exit codes, bounded resource use, redaction, and version/build identity. Destructive database/data operations require exact scope and confirmation outside automated migration contexts.

Bootstrap reports compiler, CMake, Ninja, Conan, platform SDK, and install guidance for Arch/Ubuntu/macOS. It does not install packages. Tool tests use temporary directories/databases and corrupted/adversarial inputs.

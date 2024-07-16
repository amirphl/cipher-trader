# Plugin discovery, manifests, and lifecycle submodule plan

Define manifest fields for ID/name/version, plugin families, ABI/API range, platform/architecture, entry library, dependencies, permissions, capabilities, config schema, resources, provenance/signature, and license. Paths are canonicalized and restricted to configured roots.

Discovery validates manifest/schema/signature, duplicate IDs, dependency DAG, binary architecture, and trust policy without loading code. Initialization receives only declared host services. Sessions pin versions; load/start/stop/unload are transactional and observable. Active-session hot unload/reload is initially forbidden.

Tests cover malformed/oversized manifests, traversal/symlink attacks, dependency cycles, incompatible ABI, partial initialization, resource cleanup, duplicate capability IDs, config migration, signature/trust changes, and process-isolated crash behavior. Plugin inventory is available through CLI/API/SBOM.

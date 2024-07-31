# CMake package plan

Define one target per application/library/adapter/plugin test fixture with explicit public/private dependencies, C++23 required, extensions disabled, hidden symbol visibility by default, and warnings applied only to project targets. Generate compile commands for clangd.

Provide presets for development GCC/Clang/Apple Clang, release, LTO, ASan, UBSan, TSan, coverage, fuzz, and benchmark. Conan's generated toolchain/dependency targets integrate without hand-written global include/link directories. Installation/export/package rules remain separate from build-tree usage.

CI validates the target dependency graph, no cycles/forbidden edges, no accidental third-party header leakage, reproducible options, and install-tree consumer tests. `CMakeUserPresets.json` stays uncommitted; platform variations live in documented presets/profiles rather than ad hoc flags.

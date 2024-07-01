# Planning and Jesse baseline manifest

## Frozen inputs for this planning set

| Input | Identity |
| --- | --- |
| Jesse checkout | commit `44a0ed432fd74133edaf273f3b56100042f564b3`, described as `v3.1.1`, clean at inventory time |
| Architectural plan | `plan.md`, SHA-256 `cb940324457554b8afb1a606fb5a8056a4e013dda9ed7a70634bbc40b01a9852` |
| Quantitative-platform addendum | `extra.md`, SHA-256 `72bee80b7c1b6eca24f7c202507b2746997e06ae557a7f10c29a8b6e293faa7c` |
| Dependency guide | `third-party.md`, SHA-256 `ec30bbf3cb7cdb6c1c4019e0489a8b39eb94868ca66000fa286c0e30ae47b81e` |

These identities make the planning review reproducible. The plan/addendum/dependency hashes above include the implementation-readiness refinements and supersede the original input hashes (`0f2cd0e2…`, `f4322bc9…`, and `9d0e4962…` respectively), which remain historical provenance rather than current-file identities. Implementation phase 0 must create an executable fixture manifest against the same Jesse commit or deliberately re-freeze a newer commit and update every affected compatibility record.

## Jesse inventory observed

The main package contains 603 Python source files when generated static UI files and bundled Apex SDK blobs are excluded. This includes seven root modules and the following package counts: candle pipelines 5, controllers 24, enums 1, exceptions 1, exchanges 4, factories 3, indicators 175 including the package export file, internal libs 3, MCP 32, models 28, modes/import drivers 73, repositories 11, research 16, routes 1, services 48, store 11, and strategies/test strategies 158. The standalone test tree contains 60 Python files.

The generated dashboard distribution remains a control-plane artifact. The architecture-specific/generated Apex zkLink Python blobs remain provenance and protocol-analysis inputs only. Neither is treated as handwritten C++ translation scope.

## Baseline-change policy

Do not silently combine features from another Jesse revision with these plans. A rebase requires a changed-file inventory, feature/API/schema/test diff, updated source-coverage matrix, new plan/dependency checksums, and explicit decisions for changed golden behavior. External live ecosystem repositories and jesse-rust must be pinned separately when their fixtures are collected; this checkout alone cannot establish their full behavior.

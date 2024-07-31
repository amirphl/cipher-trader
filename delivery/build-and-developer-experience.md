# Build and developer experience plan

Provide equivalent documented workflows on Arch, Ubuntu, and macOS using CMake, Ninja, Conan 2, presets, profiles, and lockfiles. Supported compiler gates begin at GCC 14+, Clang 18+, and current Apple Clang, with feature-test guards for uneven C++23 libraries.

Presets cover development, release/LTO, ASan, UBSan, TSan, coverage, benchmark, and fuzz. Conan profiles cover Linux GCC/Clang and macOS Apple Clang ARM64/x86_64 where supported. clangd and `compile_commands.json` are standard across editors.

Formatting uses one committed clang-format configuration. clang-tidy enables selected bugprone, performance, modernize, readability, core-guideline, and CERT checks. Project warnings include Wall/extra/pedantic/shadow/conversion/sign-conversion/format classes and are errors in CI for project code, not third-party headers.

Bootstrap diagnoses prerequisites and prints OS-specific install guidance without mutating the OS. A clean locked checkout can configure, build, test, and install through presets; install-tree consumer tests validate packaging.

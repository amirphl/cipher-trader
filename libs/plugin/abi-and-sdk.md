# Plugin ABI and SDK submodule plan

Specify the C ABI entry point, ABI major/minor negotiation, fixed-width types, opaque handles, function tables, structure-size extension, host allocator/free callbacks, strings/bytes, error records, cancellation, and thread/callback rules. No STL, C++ exceptions, RTTI, templates, or dependency-owned objects cross the boundary.

The header-only C++23 SDK wraps handles and tables with RAII and typed helpers but remains an adapter to the C ABI. Ownership/lifetime is explicit for every argument/result. Host capabilities and optional functions support forward/backward-compatible negotiation.

Compatibility fixtures are compiled by each supported compiler/standard library/architecture and exercised against multiple host/plugin minor versions. Sanitizers test allocation and callback misuse. ABI breaks require a new major and parallel-loader migration plan.

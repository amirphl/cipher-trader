# Plugin ABI and SDK submodule plan

Specify the C ABI entry point, ABI major/minor negotiation, fixed-width types, opaque handles, function tables, structure-size extension, host allocator/free callbacks, strings/bytes, error records, cancellation, and thread/callback rules. No Rust standard-library values, panics, trait objects, compiler-specific layout, or dependency-owned objects cross the boundary.

The Rust SDK wraps handles and tables in ownership-safe types with typed helpers while remaining an adapter to the C ABI. Ownership and lifetimes are explicit for every argument and result. Unsafe code is limited to the reviewed FFI module. Host capabilities and optional functions support forward/backward-compatible negotiation.

Compatibility fixtures are compiled for each supported target, C compiler used by external plugins, and architecture, then exercised against multiple host/plugin minor versions. Sanitizers and Rust Miri/FFI checks cover allocation and callback misuse where supported. ABI breaks require a new major and parallel-loader migration plan.

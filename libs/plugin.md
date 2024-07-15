# `plugin` library plan

## Responsibility

Define an independently versioned stable C ABI, modern C++ SDK wrapper, plugin manifests, discovery, compatibility negotiation, capabilities, configuration schemas, lifecycle, resource ownership and error conversion. `security` implements signature verification; plugin owns the policy deciding which verified signers/unsigned development artifacts may load.

## ABI

The public binary boundary uses opaque handles, fixed-width scalars, byte/string views with explicit ownership, function tables, structure sizes, ABI major/minor, and host callbacks. STL containers, exceptions, RTTI objects, allocators, and C++ virtual classes never cross it. The host and plugin agree on allocation/free callbacks and thread/callback rules.

## Plugin families

Support strategy, venue, market-data, alternative-data, risk/scenario, portfolio-optimizer, indicator, execution-mechanism/algorithm, notification, model-runtime and signer plugins. Each manifest declares plugin/API version, platform/architecture, dependencies, permissions, capabilities, configuration schema, resources, and provenance. First-party internal components may use C++ directly but should exercise equivalent contracts where feasible.

## Lifecycle and isolation

Discovery validates path, manifest, signature/trust, duplicate IDs, dependency graph, and ABI before load. Initialization is transactional; failed plugins release resources. Sessions pin exact versions. Hot replacement is initially forbidden for active sessions. Untrusted research plugins should run in worker processes; live plugins require explicit operator trust.

## Verification

Build compatibility fixtures across GCC/libstdc++, Clang/libstdc++, Apple Clang/libc++, debug/release, and supported architectures. Test old/new minor negotiation, structure truncation/extension, ownership, callback cancellation, plugin crash containment where process-isolated, capability/config validation, and clear diagnostics.

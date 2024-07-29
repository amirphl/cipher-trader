# Python sidecars plan

Python is temporarily retained only for capabilities without acceptable native parity: the official MCP SDK, Optuna orchestration, and arbitrary sklearn-compatible training. Sidecars are separate processes outside `traderd`; they communicate through authenticated, versioned APIs or IPC and never share engine memory.

Every sidecar has a minimal locked environment, resource limits, health endpoint, structured logs, protocol version, restart policy, and explicit sunset criteria. C++ is exposed upward through pybind11 only where batch performance justifies it; CPython is not embedded in the live trading process.

# Backpressure-policy submodule plan

Every bounded channel selects a typed policy: block producer, drop oldest, drop newest, coalesce, disconnect-and-recover or fatal. Event-class policy is part of configuration and diagnostics, not an implicit queue default.

Execution/fill/accounting facts are lossless; UI/chart observations may coalesce; order-book loss triggers gap recovery. Policies expose depth, lag, drops/coalesces and high-water marks. Tests saturate each queue and prove the documented safety response without deadlock.

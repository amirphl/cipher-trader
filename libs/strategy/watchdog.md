# Strategy callback-watchdog submodule plan

Measure callback wall/CPU duration, queue lag and consecutive budget violations with monotonic clocks. Budgets and hysteresis are per callback/session/profile; observations feed metrics and a policy state machine rather than ad hoc logging.

Actions progress through warn, throttle/skip only where semantics permit, isolate/restart, disable, or independent risk/kill response. Execution and account facts cannot be skipped. Tests use injected clocks and blocked/crashing strategies to prove thresholds, recovery and operator evidence.

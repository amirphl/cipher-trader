# Clock-synchronization submodule plan

Estimate system drift, venue clock offset, NTP/PTP health and discontinuities from injected samples. Publish offset, uncertainty, age and `Healthy`, `Degraded`, `Jumped` or `Unknown` status; never silently rewrite original timestamps.

Consumers choose whether corrected time is admissible for ordering, latency or display. Observability exports offset/jump metrics and live risk may react to unhealthy clocks. Deterministic fixtures simulate drift, asymmetry, jumps, stale samples and recovery.

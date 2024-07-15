# Order-book reconstruction submodule plan

Own snapshot building, delta sequencing, gap detection and recovery state machine. `FeedHealth` includes initializing, healthy, gapped, rebuilding, stale and failed states with transition reasons and timestamps.

On a gap, stop publishing tradable book state, buffer within bounded limits, request a new snapshot, validate overlap, replay eligible deltas and emit a recovery boundary. Overflow or irreconcilable sequence fails closed. State-machine tables generate unit/property/fuzz tests.

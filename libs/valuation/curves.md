# Curve interface submodule plan

Define domain-facing discount, forward, funding and borrow curve interfaces, conventions, dated nodes, interpolation/extrapolation identity and calibration provenance. QuantLib may implement models privately after dependency review; its types never cross the public boundary.

Curves are immutable as-of snapshots linked to reference-data versions. Tests cover tenor/day-count/calendar conventions, interpolation vectors, missing nodes and historical reconstruction. Advanced calibration is phased with FX/options scope.

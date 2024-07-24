# Valuation service submodule plan

Resolve instrument-specific valuation policy against an immutable market/reference snapshot and return price plus provenance/quality. Batch portfolio valuation uses one common as-of boundary and caches only within that boundary.

Policy precedence is typed configuration with provenance. Tests cover unavailable primary source, fallback, crossed quotes, marks/indices, settlement and custom model isolation. Risk may require stricter admissibility than reports.

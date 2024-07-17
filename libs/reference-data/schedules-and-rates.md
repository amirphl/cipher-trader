# Reference schedules and curves submodule plan

Own versioned fee tiers, margin parameters, borrow/risk-free rates and funding, discount, forward and borrow curve observations or definitions. The domain interface exposes dated nodes, interpolation-policy identity and quality; pricing models remain in valuation.

Adapters import source data with provenance and uncertainty. Historical consumers perform as-of lookup, never use current defaults silently. Tests cover schedule boundaries, missing tenors, currency/day-count conventions and corrected sources.

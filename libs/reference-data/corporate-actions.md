# Corporate-action submodule plan

Reserve a versioned `CorporateActionEvent` family and effective-dated records for dividends, splits, symbol changes, mergers and delistings. Full equity support is P2, but market-data, position and dataset schemas must not assume instruments or prices are immutable forever.

Define provenance, announcement/ex/effective/pay timestamps, cancellation/correction and adjustment-policy metadata. Future implementation must produce explicit accounting/position transformations rather than silently back-adjusting canonical raw data.

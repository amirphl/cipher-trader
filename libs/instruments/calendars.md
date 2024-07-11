# Trading calendars submodule plan

Model timezone, weekly sessions, intraday breaks, weekends, holidays, early/late closes, settlement business days, rollover cutoffs, and calendar versions. A 24/7 calendar is a normal configuration. Session, trading day, bar boundary, expiry, and value-date calculations are explicit operations.

Calendar data has source/provenance and update policy. Historical simulations pin a version; live sessions detect material updates and apply them at safe boundaries. Venue hours and instrument hours can intersect without conflation.

Tests cover DST gaps/folds, New York/London overlap, FX weekend, holiday/early close, leap year/month end, overnight sessions, option expiry, triple swap, and multi-calendar portfolios. Completion requires no simulator assumption of continuous minutes or fixed 252/365 annualization.

# Leakage-safe temporal-split submodule plan

Construct explicit train, validation and test windows for purged K-fold, embargoed folds, rolling walk-forward and anchored walk-forward. Labels/features declare lookback and outcome horizons so overlapping information can be purged mechanically.

Split manifests are immutable research inputs. Validation rejects overlapping protected intervals and optimizing against held-out results. Property tests cover boundary conditions, irregular calendars, multi-instrument alignment and empty folds.

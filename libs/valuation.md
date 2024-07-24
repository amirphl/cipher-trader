# `valuation` library plan

## Responsibility

Own centralized, as-of valuation and domain-facing rate/curve interfaces so positions and risk do not choose prices independently. Portfolio owns holdings; market/reference data supply observations; models supply prices.

## Policies

Valuation bases include last, mid, mark, index, settlement, model and explicitly registered custom policies. Results carry source timestamp, currency, quality/staleness, model/version and conversion path. Missing/stale values follow consumer-specific fail-closed policy.

## Verification

Test identical portfolio/risk/accounting views at an event boundary, multi-currency conversions, stale/fallback rules, derivatives and replay. Completion requires all PnL/exposure reports to cite a valuation policy/version rather than read arbitrary prices.

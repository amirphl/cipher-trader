# `data_quality` library plan

## Responsibility

Own reusable live-event and historical-dataset validation, quality findings, severity/policy classification and quality summaries. It observes data; it does not mutate canonical raw facts or invent repairs without a versioned transformation.

## Rules and outputs

Detect duplicates, timestamp regression, sequence gaps, invalid OHLC, crossed books, negative price/quantity, extreme jumps, stale feeds and inconsistent metadata. Findings include rule/version, evidence, scope and disposition: accept, flag, quarantine, reject, rebuild or halt.

## Verification

Synthetic corruptions and venue fixtures validate sensitivity and false-positive policy. Dataset versions store quality status and reports. Live health integrates with risk/degradation policy; historical import cannot become research-ready until configured gates pass.

# `model_governance` library plan

## Responsibility

Own model/artifact registry lifecycle, approval, deployment authorization, champion/challenger promotion, drift/performance monitoring, rollback, and retirement. `research/ml` owns feature/training/inference contracts; this library governs whether and where an artifact may run.

## Registry and lifecycle

A model record links model and preprocessing artifacts, ordered feature/label schema, training/evaluation datasets and splits, code/environment/dependency hashes, metrics/calibration, supported tasks/operators/platforms, signature/provenance, owner, and risk approval. Versions are immutable.

States include draft, validated, pending-approval, approved, research-only, shadow, canary, production, suspended, rolled-back, and retired. Transitions require authorized, audited evidence. Live deployment binds an exact model/preprocessing/feature-graph/config version and compatible strategy scopes. Unsupported or untrusted artifacts fail closed.

## Promotion and rollback

Champion/challenger comparisons align decisions by event boundary and report signals, predictions, orders, risk, execution quality, and outcomes. Promotion requires predefined sample/performance/safety gates and canary limits. Rollback selects a compatible signed artifact and feature schema at a safe boundary, snapshots state, and records the change; it cannot alter past results.

## Live monitoring

Monitor feature availability/distribution, missing/nonfinite rates, prediction/score/probability drift, calibration where outcomes exist, realized performance, threshold behavior, latency, resource use, and inference/schema errors. Use population/distribution and task-appropriate drift statistics with sample-size and regime metadata.

Delayed labels link to original prediction/decision identity and availability time. Alerts can reduce allocation, disable new exposure, switch to approved fallback, or suspend the model through risk policy. Monitoring remains off the authoritative hot path and cannot silently retrain or replace a production artifact.

## Verification

Tests cover authorization, signature/tamper, incompatible schema/operators, approval and transition races, champion/challenger alignment, drift with known synthetic changes, delayed/corrected labels, fallback and rollback, sidecar outage, deterministic replay under pinned versions, and redacted audit/evidence export.

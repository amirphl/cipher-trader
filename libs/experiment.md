# `experiment` library plan

## Responsibility

Own lightweight experiment/run metadata comparable in purpose—not API—to MLflow: immutable inputs, parameters, code/build identity, metrics, artifacts, tags, status and parent/trial relationships. It does not execute jobs or store bulk datasets.

## Lifecycle

Runs begin from a complete reproducibility manifest, accept idempotent metric/artifact events and end in succeeded, failed or canceled status. Artifacts use content addresses; secret/config redaction happens before persistence. Comparisons require compatible semantic/data versions or disclose differences.

## Verification

Test retries, duplicate events, crash recovery, artifact checksum, parent-child trials and reproduction from exported manifests. The experiment store remains optional for live trading and cannot block engine progress.

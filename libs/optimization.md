# `optimization` library plan

## Responsibility

Own optimization study/trial semantics, search-space validation, objective definitions, pruning requests and deterministic trial identities. Research orchestrates studies; workers execute trials; experiment stores evidence.

## Boundary and proof

Search algorithms are replaceable adapters, including the temporary Optuna sidecar. Trial inputs resolve immutable manifests and addressable RNG keys, so scheduling order does not alter results. Tests cover conditional spaces, resume, duplicate trials, multi-objective comparison and sidecar loss. Existing `research/optimization` becomes a facade during extraction.

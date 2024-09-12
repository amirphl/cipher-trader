# `optunad` sidecar plan

## Scope

Provide Optuna study, trial, sampler, pruner, and persistence semantics while Rust workers perform all backtests. Python never enters a research worker or trading process.

## Protocol

`researchd` creates a study with a versioned heterogeneous search-space schema, objective directions, sampler/pruner settings, seed, and storage reference. The sidecar returns trial IDs and parameters, receives intermediate and final objective values, and records prune/fail/complete outcomes idempotently. Heartbeats and leases recover abandoned trials.

## Compatibility

Map Jesse hyperparameter definitions, DNA/default values, train/test splits, objective functions, best-candidate counts, resume/rerun behavior, and session progress. Store strategy/data/config digests with every study to reject incompatible resume.

## Reliability and security

Use bounded requests, authentication, timeouts, locked dependencies, and database least privilege. A sidecar outage pauses new trials without corrupting completed ones. Trial workers remain killable and isolated.

## Sunset

Native replacement requires study storage, random/grid/TPE/CMA-ES/Bayesian samplers, pruning, multi-objective support, deterministic tests, and migration of existing studies. Numerical optimizers such as NLopt are not considered equivalent by themselves.

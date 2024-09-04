# Optimization submodule plan

Define parameter spaces, trial identity/seed, objectives/directions, constraints, sampler/pruner abstraction, train/test or walk-forward splits, resource budgets, progress, best candidates, checkpoint/resume, and result provenance.

`researchd` runs every trial in an isolated process. Initially `optunad` owns study/sampler/pruner persistence; Rust owns trial execution and fitness metrics. Tokio/Rayon may coordinate local work but does not replace process isolation. Results include strategy/data/config/model digests and reject incompatible resume.

Migrate Jesse hyperparameters/DNA, objective choices, trials/core count, best candidate list, optimization sessions, rerun/resume/terminate, logs, and isolation. Tests cover invalid spaces, deterministic random/grid trials, pruning/cancellation, worker crash, orphan recovery, no state leakage, and train/test alignment.

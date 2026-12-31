# `rng` library plan

## Responsibility

Own deterministic, addressable random streams for simulation, optimization and statistical procedures. Core results may not depend on standard-library distribution implementations, thread schedules or worker counts.

## Model and boundary

Each draw is addressed by reproducibility seed, trial, named stream and logical index. A counter-based generator such as Philox/Random123 is evaluated under `third-party.md`; public contracts expose domain draws and algorithm/version metadata rather than vendor types. Distribution transforms use frozen algorithms and golden vectors.

## Verification

Prove identical streams across supported Rust targets, CPU dispatch paths, chunk sizes, process layouts and worker counts. Test stream separation, index overflow, rejection sampling and version migration. Existing `numeric/random-streams` becomes a compatibility facade and then retires.

# ADR-0005: Measured deterministic scaling

Status: Accepted

## Context

A single writer per session is the correctness baseline, but high-rate multi-instrument books, feature graphs, and portfolio-wide risk can exceed one core. Arbitrary shared-state threading would undermine determinism and recoverability.

## Decision

Scale across independent sessions and research processes first. Within a session, offload parsing, independent book ownership, pure feature/valuation work, and infrastructure only through immutable sequenced inputs. Measure single-writer capacity before introducing internal partitioning.

Any future shard design requires stable account/instrument dependency partitioning, global watermark coordination, central capital/risk reservations, deterministic reductions, and globally consistent journal/snapshot boundaries. Mutable shared order/portfolio maps and unbounded locks are prohibited. Topology-invariant exact results are required for parity-certified use.

## Consequences

The initial implementation stays simple and measurable. Capacity limits and overload policies are explicit. Partitioning, if needed, becomes a separate semantic and recovery project rather than an invisible optimization.

## Verification

Benchmark realistic multi-instrument/global-risk workloads and tails. Differential tests vary batches, workers, shard counts, and registration order. Chaos tests recover one logical session across every coordinator/shard crash boundary.

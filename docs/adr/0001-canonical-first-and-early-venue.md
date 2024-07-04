# ADR-0001: Canonical-first delivery and early venue vertical slice

Status: Accepted

## Context

The program contains broad research, multi-asset, adapter, UI, and performance goals. Building all breadth before exercising real venue facts would defer the highest integration and execution risks. A second accelerated engine also creates a semantic-divergence risk.

## Decision

Implement the canonical event engine and one exact accounting/OMS vertical slice first. Begin a thin real venue path as soon as that slice can consume external facts, progressing through captured payload, historical/public feed, private account feed, paper, shadow, testnet/demo, and human-approved limited live canary. Broad indicator and adapter migration follows the proven path.

Implement accelerated replay only after representative benchmarks justify it. Each optimization has explicit strategy/workload eligibility, a disable switch, and differential proof. Unknown behavior falls back to canonical execution with visible evidence.

## Consequences

The first release evidence arrives earlier and venue abstractions are tested against reality. Canonical performance may remain sufficient for some workloads. Fast-path claims require per-workload proof rather than a universal fast-mode label.

## Verification

The vertical slice produces reviewed parity/state fingerprints, crash/recovery evidence, benchmark baselines, and real-feed/paper/shadow reports. Acceleration compares every exact field and callback/intent/journal boundary.

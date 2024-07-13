# `latency` library plan

## Responsibility

Own composable latency models for market delivery, strategy computation, order gateway, venue acknowledgement and blockchain stages. Supported forms include zero, constant, empirical distribution and direct recorded-timestamp replay.

## Semantics

Latency schedules visibility/effects through engine time; it never edits event timestamps in place. Stochastic samples use named addressable streams, while recorded models retain source provenance. Profiles may separate one-way components and clock uncertainty.

## Verification

Test zero/constant boundaries, distribution vectors, causality, timer ties, snapshot continuation and canonical/accelerated parity. Calibration artifacts and model versions enter manifests. Live latency measurement is an observability concern but can feed offline calibration.

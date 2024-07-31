# Quantitative-platform addendum roadmap

## P0: design before implementation

Freeze trading semantics, instrument/symbology, exact multi-currency accounting, tick-first event and timestamp models, effective-dated reference data, canonical/accelerated equivalence, Strategy SDK/plugin versions, dataset identity/versioning, addressable RNG and error/recovery semantics. P0 exits only when specifications, dependency ownership and conformance-fixture formats are reviewed.

## P1: build with the core rewrite

Implement order-book reconstruction, quality gates, microstructure/latency/cost models and real-execution calibration, experiments, Python/Arrow interoperability, workers/resources, feature graphs, journal/record/replay, reconciliation, basic portfolio construction/capital allocation/netting, initial execution algorithms/TCA, ex-ante scenario risk, model-governance foundations, bitemporal alternative-data contracts, continuous ingest/compaction, operator frontend workflows, profiling and benchmark CI. Each capability is promoted behind stable ports and must pass its correctness, recovery and performance evidence.

## P2: mature extensions

Add L3 queue simulation, calibrated impact, Aeron, hardware timestamping, NUMA specialization, hot reload, distributed research clusters with data-local scheduling, advanced portfolio optimizers and adaptive execution, full model-governance automation, broad alternative-data providers, advanced statistical validation, optional GPU kernels, institutional binary feeds, active-standby/site recovery automation, colocated kernel-bypass profiles, full DEX microstructure and advanced options risk only after the underlying contracts prove stable. P2 seams are designed now but do not inflate v1 operational scope.

## Sequencing rule

No phase may implement an optimization before its semantic reference, dataset identity and measurement method exist. The program board tracks the 97-section matrix and the production evidence ledger together.

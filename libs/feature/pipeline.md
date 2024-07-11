# Event transformation pipeline submodule plan

Model raw feed/alternative facts → normalization/availability gate → filter → resample → feature → strategy as composable typed nodes. Nodes declare whether they are stateless or stateful, their checkpoint schema, ordering/watermark requirement, publication/availability/revision policy, backpressure behavior and correction policy.

Pipelines run in canonical streaming and research batch modes from one description. Configuration validation prevents type/fidelity mismatch and hidden lookahead. Fixtures cover restart, branching, fan-in, late events and batch/stream parity.

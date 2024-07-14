# `monte_carlo` library plan

## Responsibility

Own scenario/sample definitions, path/trial identity, aggregation and convergence metadata for Monte Carlo research and ex-ante portfolio scenario risk. Models themselves live with their domain, scenario-risk or statistics package.

## Determinism and proof

Every sample uses an addressable RNG key, making results independent of batching and worker count. Streaming aggregation avoids retaining every path while preserving optional audited samples. Tests compare single/multi-worker, resume/checkpoint, reordered trials and known distributions. Existing `research/monte-carlo` becomes a compatibility facade.

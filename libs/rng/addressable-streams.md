# Addressable random-stream submodule plan

Define stable key derivation from master seed, experiment/trial identity, stream label and sample index. Labels are registered semantic names so adding a new stochastic model cannot perturb existing sequences.

Support stateless indexed access and cheap local cursors whose checkpoint includes the logical index. Journal/reproducibility manifests store generator and transform versions. Cross-language test vectors permit Python clients to reproduce declared draws without owning engine randomness.

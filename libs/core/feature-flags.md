# Typed feature-flag submodule plan

Define centrally registered, typed flags for experimental capabilities such as DEX execution, L3 replay, GPU indicators, accelerated replay revisions, advanced portfolio optimizers, adaptive routing, distributed workers, kernel-bypass transport and automated model promotion. Each flag has owner, maturity, default per deployment/durability profile, compatibility impact and planned removal/promotion.

Flags are resolved through typed configuration with provenance and recorded in manifests. Domain code receives capability objects rather than reading string keys. Unknown flags fail validation; incompatible combinations are rejected. Tests cover defaults, overrides, manifest identity and removal migrations.

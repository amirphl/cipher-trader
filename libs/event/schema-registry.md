# Event schema-registry submodule plan

Allocate stable schema IDs, versions and message-type IDs with ownership, compatibility classification and lifecycle status. Generated or hand-authored codecs must conform to canonical schemas; raw memory images are never durable or wire formats.

CI checks ID uniqueness, field-number reuse, required-field changes and fixture compatibility. Unknown optional fields survive supported forwarding paths. Journal and worker/API registries remain independently versioned but share governance tooling.

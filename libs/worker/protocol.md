# Worker protocol submodule plan

Define canonical schemas, feature negotiation and state machine for lease → accepted → running/checkpointing → terminal. MessagePack or Protobuf codecs are adapters; schema meaning remains encoding-neutral.

Large payloads are content-addressed references with verified checksums. Heartbeats carry lease/resource health, not progress truth. Compatibility fixtures cover supported version pairs, unknown optional fields and typed failures.

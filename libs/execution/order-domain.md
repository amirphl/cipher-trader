# Order and fill domain submodule plan

Define exact typed order requests, accepted orders, fills, fee components, time-in-force, flags, triggers, contingencies, parent/child relationships, and CLOB order state. Requested, acknowledged, filled, remaining, canceled, and effective quantities are separate.

Internal logical order ID, client order ID, and venue order ID are distinct. Timestamps cover creation, durable intent, send, acknowledgment, fill, cancel/replace, and terminal outcome. A fill is immutable and deduplicated by venue identity/provenance. Rejections and expirations carry normalized plus raw adapter reason references.

Migrate Jesse Order fields/properties and submitted-via semantics without persistence inheritance or float values. Test construction invariants, exact values, partial fill accumulation, average price/fees, terminal states, and canonical serialization.

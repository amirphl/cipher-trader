# API DTO and validation submodule plan

Define transport-neutral versioned request/response DTOs, enums, exact decimal/time encodings, IDs, pagination, errors, and validation. DTOs map explicitly to commands/queries and never expose database rows or mutable domain objects.

Inventory all Jesse request models and controller outputs, then classify fields as preserved, renamed, corrected, deprecated, or removed. JSON schemas/OpenAPI are generated later from one authority. Nonfinite numbers are rejected or represented by documented nullable/status fields, never invalid JSON.

Contract tests snapshot v1/v2 bodies, defaults, unknown fields, bounds, dates/times, legacy config normalization, errors/status codes, and forward-compatible optional fields. Security limits cover nesting, strings, arrays, uploads, and batch sizes.

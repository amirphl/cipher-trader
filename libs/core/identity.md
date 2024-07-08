# Core identity submodule plan

Own strong identifiers for every durable or correlated entity. IDs have explicit generation source, parsing/formatting, byte representation, comparison, hashing, nullability policy, and canonical serialization. Types for session, strategy, plugin, venue, account, instrument, order, fill, trade, job, dataset, transaction, request, and event/journal sequence cannot implicitly convert to one another.

Generation must be collision-safe across processes and deterministic where fixtures require stable IDs. External venue IDs remain strings/bytes in namespaced wrapper types and never replace internal logical IDs. Client order IDs derive from stable logical identity plus adapter-safe encoding, with length/character constraints declared per venue.

Implementation begins with an identifier inventory and persistence/API encoding decision, then parsing/generation, formatters/hashers, and compatibility aliases. Tests cover invalid encodings, case rules, max length, ordering, round trips, collision smoke tests, redaction, and stable fixture generation. Completion requires all domain records and telemetry to use typed IDs rather than raw strings.

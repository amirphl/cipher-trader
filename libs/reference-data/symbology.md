# Symbology submodule plan

Map permanent asset/instrument/contract/venue IDs to effective-dated exchange, provider, user and legacy aliases. Parsing is context-aware: the same text may map differently by venue and date, while ambiguity is an error.

Support symbol changes and delistings without changing permanent identity. Import/export APIs preserve original source symbols for forensics. Tests cover alias reuse, case rules, composite FX symbols, derivative expiries, option strikes and cross-provider mapping.

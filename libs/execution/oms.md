# OMS and EMS submodule plan

The OMS owns logical order state and transition validation; the EMS owns venue selection, transmission, and mechanism-specific command coordination. Adapters are stateless with respect to authoritative order truth beyond connection/session necessities.

State machines cover submit, ack/reject, partial/full fill, pending cancel, cancel/reject, amend/replace, expiry, suspend, and late race outcomes. Parent/child, OCO/bracket, reduce-only, and batch semantics are explicit. Derived events update portfolio/accounting only once using fill identity.

Model-based tests enumerate allowed/forbidden transitions and random event sequences. Differential fixtures cover Jesse smart ordering, conflicts, sort order, multiple entries/exits, protective siblings, cancellation, partial execution, and spot/futures mode behavior. Impossible transitions fail visibly and trigger reconciliation policy.

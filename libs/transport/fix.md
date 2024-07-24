# FIX transport support submodule plan

Wrap QuickFIX under a narrow transport/session port for FX and future institutional adapters. Own session configuration translation, logon/logout/heartbeat, sequence persistence/reset, resend/gap-fill, raw message ingress/egress, and transport health; business FIX mapping belongs to the adapter.

Credential references, TLS/network policy, CompIDs, dictionaries, trading sessions, and sequence stores are validated before connect. Raw FIX messages are redacted and size-bounded. Reconnect state distinguishes transport logged on from business reconciliation readiness.

Tests use a counterparty simulator for sequence gaps, resend, duplicate PossDup, rejects, heartbeats, disconnect/logon, clock skew, malformed messages, persistence recovery, and clean shutdown. QuickFIX types never cross into engine/execution contracts.

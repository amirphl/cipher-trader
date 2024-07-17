# FIX protocol submodule plan

Own session/message model boundaries, dictionaries, sequence persistence/recovery, resend/gap-fill and typed normalized message access, with QuickFIX considered as a private implementation dependency. Broker adapters own field mappings and business policy.

Certification fixtures cover logon/logout, sequence reset, resend, duplicate possession, rejects and malformed fields. FIX parser/session state machines receive fuzz and transition-table tests.

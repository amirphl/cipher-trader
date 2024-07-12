# Raw market-data recorder submodule plan

Capture source frames where licensing/security permits and normalized events before strategy processing. Attach source connection, four timestamps, sequence/gap health, codec/schema versions and checksums so forensic replay can reconstruct what was received and what was observed.

Recording is loss-aware and bounded: inability to retain a required stream emits an immediate health/failure decision. Segment encryption, redaction, retention and export run outside the hot ingest callback. Tests cover reconnect, burst load, disk faults and raw-to-normalized correlation.

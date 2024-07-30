# Integration test package plan

Exercise collaborating modules across real boundaries: engine with strategy/allocation/OMS/portfolio/ledger/risk/simulation; execution algorithms with simulated and fake venues; storage with real PostgreSQL, Parquet, DuckDB and object-store fakes; compaction/catalog publication; transport with local HTTP/WS/FIX/RPC simulators; API with repositories/process fakes; frontend contract harness; model governance with signed artifacts; and plugin host with compiled fixture plugins.

Use disposable explicit database schemas, temporary directories, loopback servers, deterministic certificates/clocks, and bounded timeouts. Never point reset/purge tests at public or ordinary development schemas. External internet and live venues are excluded from repeatable CI integration tests.

Scenarios cover transactions, migrations, import resume, sequence gaps, reconnect, job launch/status, WebSocket cursor recovery, plugin negotiation, chart/report storage, and clean shutdown. Failures must identify the boundary and retain artifacts needed for diagnosis without secrets.

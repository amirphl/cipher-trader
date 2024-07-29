# End-to-end test package plan

Run packaged applications and sidecars through user workflows: service startup/health/shutdown, auth/config, strategy management, data catalog/import/compaction/lineage, backtest/report/chart/download, optimization/Monte Carlo/significance lifecycle, targets/allocation and execution algorithms, scenario risk, model approval/drift/rollback, paper/shadow sessions, reconciliation views, failover/restore drills, plugins, credentials, notifications, frontend workspaces and guarded administration.

Contract suites exercise CLI machine output, v1/v2 REST, WebSocket resume, MCP tools/resources, and existing dashboard expectations. Test data and schemas are disposable and explicitly named. Browser/static dashboard testing remains separable from backend correctness.

Venue certification uses opt-in network suites against sandbox/testnet/demo accounts with no withdrawals and strict limits. Live mainnet smoke tests require human-approved runbooks and are never ordinary CI. Evidence records API versions, timestamps, account state, and sanitized logs.

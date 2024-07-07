# API sessions and jobs submodule plan

Provide uniform resource state for backtest, benchmark, optimization, Monte Carlo, significance, ML training/evaluation, model approval/deployment, import/compaction/restore, rebalancing/allocation, execution-algorithm, scenario-risk and live/paper/shadow sessions. Common fields include ID, kind, state/status, immutable submitted snapshot, title/description, progress, timestamps, strategy/data/config/model/calibration digests, result/artifact links, failure, and optimistic version.

Operations include draft/create, validate/update, run, cancel, terminate, resume/rerun, list/get, annotate, logs/charts, and purge where meaningful. State transitions are owned by services, idempotent, and persisted before worker/session launch. Orphan reconciliation is visible.

Tests cover every transition, repeated commands, stale expected version, launch failure, pagination/filtering, notes, artifact availability, active-session purge protection, and compatibility with current Jesse controllers/MCP workflows.

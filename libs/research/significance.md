# Rule significance testing submodule plan

Evaluate whether a strategy entry rule has measurable edge relative to bootstrap/random-entry baselines on the same aligned market history. Define signal-only strategy contract, holding/exit assumptions, sampling universe, statistic/effect size, null distribution, p-value/confidence method, multiple-testing warning, and minimum observations.

Use deterministic named seeds and isolated workers. Alignment follows the same bar availability/warmup/calendar semantics as backtests. Results include data/strategy/config digests, sample diagnostics, distribution data, effect and uncertainty, failures, and chart artifacts.

Port Jesse rule significance simulator/bootstrap/common/plots, session lifecycle, API/MCP flows, and failure persistence. Tests cover no signals, sparse routes, invalid alignment, deterministic parallel runs, statistical reference fixtures, cancellation/orphan recovery, and honest interpretation text.

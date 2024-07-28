# Notification adapter plan

Define an asynchronous notification port for informational, warning, risk, execution, session, and operator-action messages with severity, correlation, deduplication key, routing policy, template version, and redacted fields.

Adapters cover Telegram, Discord, Slack, and generic signed webhook to preserve Jesse behavior. They own endpoint-specific formatting, credentials reference, size/rate limits, retries, and delivery receipts. Notification failure never blocks the trading event loop or changes deterministic results; critical delivery failure is visible through metrics and control-plane status.

Tests cover formatting/escaping, secret redaction, deduplication, burst limits, retries, invalid credentials, endpoint outage, malicious webhook URL policy, cancellation/shutdown, and adapter isolation. Credential CRUD belongs to auth/API/storage, not the notifier.

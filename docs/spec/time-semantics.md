# Time semantics

Status: normative implementation contract, version 1. Timestamp units and clock domains are explicit in schemas.

## Timestamp domains

- `exchange_event_time`: source-declared occurrence/effective time, with source precision and quality.
- `gateway_receive_time`: wall-clock time at the receiving gateway.
- `normalized_time`: deterministic time used for source bucketing/ordering after a declared conversion.
- `local_receive_monotonic`: local monotonic reading used for durations and health.
- `processing_time`: session wall/simulated time at a dispatch stage.
- `effective_time`: accounting or lifecycle activation time, independent of when learned.
- `recorded_time`: when a fact/version was persisted or cataloged.

Absent or synthesized source timestamps remain optional/flagged. Clock correction never overwrites original values. Monotonic values from different hosts or reboots are not compared without a host/boot identity.

Canonical serialized wall timestamps use an integer count and explicit unit, UTC offset/from-UTC interpretation, and precision. Schemas choose a range-safe representation; nanosecond fields use checked signed 64-bit integers where their documented range permits. Text formatting is lossless and ISO/RFC-compatible at API boundaries.

## Conversion and uncertainty

A conversion record identifies source clock, target clock, offset estimate, uncertainty, sample age, algorithm/version, and raw precision. Rounding is explicit and monotonicity is not manufactured by adding arbitrary increments. When a source sequence defines occurrence order but timestamps tie/regress, both the raw time and normalized ordering evidence remain available.

Latency is calculated only between compatible clock domains or through an uncertainty-bearing conversion. A negative stage duration is a quality/clock condition rather than silently clamped evidence. Kernel/NIC timestamps identify device, clock, and hardware/software timestamp mode.

## Wall, monotonic, and simulated clocks

Durations, timeouts, heartbeats, watchdogs, and backpressure use monotonic clocks. Calendar, settlement, bar, and user-display calculations use wall/calendar time. A wall-clock jump cannot directly move a monotonic deadline.

Simulated time advances only to the next eligible source, watermark, timer, lifecycle, or latency event under the canonical scheduler. It never reads host time. Replay uses recorded boundary and timer decisions where exact production reproduction is required; diagnostic mode may recompute them only when labeled.

## Watermarks and heartbeat time

Source watermark rules use normalized event time, while source freshness/heartbeat timeouts use monotonic elapsed time. The two are not conflated. A heartbeat carries source event-time progress where supported and local receive health separately. Historical end-of-input is a deterministic terminal watermark.

## Calendars and timezone data

Calendar calculations name timezone database version, calendar source/version, weekly sessions, breaks, holidays, early/late closes, settlement conventions, and rollover. DST folds require a fold/offset policy; nonexistent local times are rejected or resolved by a named calendar rule. UTC timestamps remain unambiguous.

Timezone/catalog updates create new versions. Historical manifests pin the original version. Live activation occurs at a safe boundary and records the change. Annualization uses actual sampling/calendar policy rather than a universal 252/365 constant.

Leap-second handling preserves the source representation and declares whether the internal timeline uses POSIX-style mapping or another source capability. The engine does not invent an unrepresented leap instant. Venue timestamp range, milliseconds/microseconds/nanoseconds, and future/past sanity bounds are validated.

## Clock health and risk

Clock monitoring publishes offset, drift, uncertainty, sample age, jump status, and source. Thresholds feed health and risk; they do not rewrite stored facts. Degraded required clocks can block new exposure or latency-sensitive actions.

Conformance covers DST gaps/folds, tzdb updates, leap years/seconds policy, month ends, overnight sessions, wall jumps, monotonic wrap/range policy, precision loss, asymmetric network delay, stale offset samples, watermark heartbeat timeouts, deterministic replay across hosts, and cross-domain misuse.

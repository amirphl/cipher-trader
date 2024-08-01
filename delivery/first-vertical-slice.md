# First canonical implementation vertical slice plan

## Outcome

Deliver one tiny Jesse-compatible strategy through a deterministic canonical engine, exact OMS/portfolio/ledger path, simulated venue, journal/snapshot recovery and reproducible report. Add a thin real-feed/paper/shadow composition to validate external facts early. This plan authorizes implementation work after the documentation step; it contains no implementation artifacts itself. `delivery/implementation-order.md` maps these work packages to IP-00 through IP-11 and defines all subsequent implementation units.

## Work package 0: executable baseline

- Reconfirm the pinned Jesse commit and dependency lock; extract one minimal strategy and its candles/config/catalog.
- Freeze expected orders, fills, balances, fees, PnL, metrics and known intentional corrections.
- Create fixture/schema manifests with checksums, licenses and compatibility classifications.
- Establish CMake/Conan presets, CI, formatting, static analysis, sanitizers and benchmark harness.

Gate: the Python oracle fixture runs reproducibly and the native skeleton builds/tests on the supported compiler matrix.

## Work package 1: foundational values and schemas

- Implement strong IDs, exact decimal arithmetic, timestamp domains, clocks, typed errors, configuration/provenance and canonical encoding.
- Publish foundational event, instrument/catalog, order/fill, ledger and journal schemas from `architecture/schema-artifact-catalog.md`.
- Add arbitrary-precision arithmetic and DST/time/configuration golden tests.

Gate: cross-compiler value/schema tests pass and canonical digests are stable.

## Work package 2: canonical event runtime

- Implement source/watermark/heartbeat envelopes, ingestion sequencing, boundary closure, dispatch stages, timers and bounded queues.
- Implement one session writer, immutable observer snapshots, cancellation and graceful shutdown.
- Add idle/skewed source, equal-time, late correction, timer and backpressure fixtures.

Gate: one recorded event file produces byte-identical canonical state and journal fingerprints across repeated runs.

## Work package 3: trading path

- Implement one instrument/catalog snapshot, market/bar state, strategy context and the tiny compatibility facade.
- Implement target/intent admission, basic portfolio allocation/netting, exact shared reservations, pre-trade risk and OMS transitions.
- Implement LegacyOHLCV1 or the minimal fixture-required simulated fill model, positions/lots, valuation, ledger postings and report.

Gate: reviewed native outputs match the accepted Python fixture or documented corrected behavior; exact ledger and state-machine properties pass.

## Work package 4: recovery and evidence

- Implement versioned journal, snapshots, dedup horizon, replay and first divergence report.
- Inject crashes before/after intent durability, send, fill, ledger and snapshot boundaries.
- Establish throughput/tail/memory/allocation baselines and correctness fingerprints before optimization.

Gate: knowable recovered state matches uninterrupted reference, ambiguity remains explicit, and benchmark artifacts are published.

## Work package 5: early venue composition

- Select one venue/product and freeze official endpoint/auth/sequence/precision/reconciliation specifications.
- Reuse captured payload and public live feed tests, then private read-only account streams.
- Compose paper and no-transmit shadow modes; compare live feature/order decisions with canonical expectations.
- Add reconnect, gap recovery, reconciliation, independent kill switch and redacted runbooks before testnet/demo or any limited live canary.

Gate: sustained paper/shadow evidence and reviewed reconciliation qualify the adapter for later full live certification. Real order transmission remains a separate human-authorized gate.

## Explicit follow-on work

After this slice, broaden indicators and simulation fidelity, research workers and experiments, control plane/frontend, full CEX certification and second-venue abstraction, then FX/options/DEX pilots. Portfolio optimizers, advanced execution algorithms, scenario risk, model governance, alternative data and distributed scaling follow their own P1/P2 gates but retain the schema/extension seams now defined.

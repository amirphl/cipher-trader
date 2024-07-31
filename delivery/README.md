# Delivery and governance plans

Delivery follows `delivery/first-vertical-slice.md` and the 16 phases in `delivery/migration.md`, refined by the P0/P1/P2 sequencing in `extra-roadmap.md`, with evidence-based gates rather than calendar promises. Cross-cutting plans cover dependencies, builds, functional/performance/calibration CI, release, migration, high availability/disaster recovery, supply-chain security, licensing/SBOM and ADR/repository governance.

No phase begins broad implementation while an unmet foundational gate would force domain redesign. Small exploratory spikes may inform ADRs but are discarded or promoted only after architecture review and tests.

The production evidence ledger in `architecture/production-readiness.md` is the release authority. `architecture/implementation-readiness.md` and `architecture/schema-artifact-catalog.md` define the entry artifacts; accepted foundation ADRs live under `docs/adr/`. New public contracts must also pass the independent compatibility/deprecation plan; new performance dependencies require measured benefit under the applicable tier/profile.

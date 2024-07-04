# ADR-0004: Central allocation, netting, and reservation authority

Status: Accepted

## Context

Multiple portfolio strategies can share capital, margin, accounts, and instruments. Independent order submission can double-spend collateral, create unnecessary opposite trades and fees, and cause venue self-trade events.

## Decision

Strategies emit desired positions, targets, or execution intents within authorized scopes. A versioned portfolio-construction/allocation stage resolves targets and capital budgets. A central order aggregation/netting stage consolidates approved demands before account-level margin projection, final pre-trade risk, OMS, and EMS routing. Reservations are account/scope authoritative and consumed idempotently.

Netting is policy-controlled and preserves strategy attribution and virtual fills/allocations. It never hides gross strategy exposure or overrides reduce-only, multi-leg, client-mandate, tax-lot, or self-trade constraints. Internal crossing occurs only when explicitly supported and permitted.

## Consequences

Every intent carries allocation/netting decisions and projected portfolio/risk provenance. The central stage becomes part of the canonical boundary and recovery snapshot. Strategies retain explainable virtual outcomes even when venue orders are aggregated.

## Verification

Fixtures cover opposite and same-direction strategies, shared capital/margin, partial fills, revisions/cancel races, tax/lot policy, self-trade prevention, multi-leg constraints, recovery, and exact allocation to ledger/positions.

# FX instrument submodule plan

Define FX spot contracts with base/quote currencies, pip and pipette, lot/minimum/fractional-lot rules, settlement/value-date convention, calendar/session, rollover cutoff, and venue/broker listing. Reporting/account currency is portfolio/account metadata, not instrument identity.

Symbol aliases and inverted pairs resolve through catalog metadata. Pip/lot formatting never changes exact internal units. Non-deliverable forwards, CFDs, forwards, and swaps are future distinct specifications rather than flags on FX spot.

Tests cover EUR/USD, USD/JPY, EUR/GBP, AUD/NZD, decimal/pip differences, direct/inverse aliases, holidays/DST/value dates, sessions, and lifecycle status. This contract is proven with ledger conversion/rollover before QuickFIX pilot.

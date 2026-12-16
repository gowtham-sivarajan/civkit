# ADR 0021 — Defer the first design-code module until after 0.3.0 hardening

> **Provenance:** Independent engineering review · 2026-12-16

- **Status:** Accepted (maintainer approval, 2026-12-16).
- **Date:** 2026-12-16
- **Decision ID:** D-8
- **Relation to earlier decisions:** Refines D-8 in [DECISIONS.md](../DECISIONS.md) and D-7 in [ADR 0006](0006-open-sources-and-0-1-calculations.md).

## Context

Design-code modules need clause-level citations, worked examples from openly usable sources, clear scope limits, and human engineering sign-off. The 0.3.0 release has fifteen calculations and still needs rebuilt artifacts and live-host verification. Starting a design-code module now would add a large new scope before the current calculation set is closed.

## Decision

1. Keep design-code modules deferred until after 0.3.0 hardening and human sign-off.
2. Choose the first code from user demand and an openly usable reference basis — for example IS 456 or IS 800 for users in India.
3. Implement one code at a time. Each code needs clause-level citations, reference examples, validity rules, and explicit human sign-off.

## Consequences

- 0.4 will not start with a design-code module unless the maintainer revisits this decision.
- The first design-code choice stays open until user demand and source availability are clear.

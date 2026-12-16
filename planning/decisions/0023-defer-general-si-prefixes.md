# ADR 0023 — Defer general SI prefixes and Unicode unit notation beyond 0.3.0

> **Provenance:** Independent engineering review · 2026-12-16

- **Status:** Accepted (maintainer approval, 2026-12-16; deferred beyond 0.3.0).
- **Date:** 2026-12-16
- **Decision ID:** D-21
- **Relation to earlier decisions:** Refines D-21 in [DECISIONS.md](../DECISIONS.md) and the unit contract in [API_DESIGN.md §7.1](../../docs/API_DESIGN.md).

## Context

General SI prefixes (`mN`, `µm`) and Unicode notation (`m²`, `s⁻¹`) are useful, but they create grammar ambiguity across the Rust, Python, MCP, Desktop, VS Code, MATLAB, and CAD interfaces. For example, `mm` can mean millimetre or milli-metre, and `m` can mean metre or milli. The current fixed unit list is simple and shared by every interface.

## Decision

1. Do not add general SI-prefix or Unicode unit parsing in 0.3.0. Keep the exact unit list in [API_DESIGN.md §7.1](../../docs/API_DESIGN.md).
2. Accept the maintainer's intent to support these forms eventually.
3. Before adoption, require an unambiguous grammar specification, compatibility checks across every interface, and fuzz coverage for unit parsing.

## Consequences

- 0.3.0 keeps the fixed, documented unit table.
- A future unit-parser expansion needs its own design and test work.

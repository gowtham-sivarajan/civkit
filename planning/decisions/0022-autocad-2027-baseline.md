# ADR 0022 — AutoCAD and Civil 3D 2027 baseline

> **Provenance:** Independent engineering review · 2026-12-16

- **Status:** Accepted (maintainer approval, 2026-12-16).
- **Date:** 2026-12-16
- **Decision ID:** D-9
- **Relation to earlier decisions:** Refines D-9 in [DECISIONS.md](../DECISIONS.md) and the CAD integration in [ADR 0016](0016-drawing-analysis.md).

## Context

The current CAD build targets the installed AutoCAD 2027 managed SDK with .NET 10 on Windows x64. In-host AutoCAD GUI and Civil 3D 2027 checks are still open, and the candidate packages keep the `-unverified` suffix. Supporting older releases needs extra SDK references, build configurations, and host tests.

## Decision

1. Support AutoCAD 2027 and Civil 3D 2027 on Windows x64 with .NET 10 for the current release line.
2. Add AutoCAD or Civil 3D 2025/2026 (.NET 8) only after clear user demand, with a separate build and host-test matrix.
3. Keep live Autodesk host verification open and keep the CAD candidate packages marked `-unverified` until those checks pass.

## Consequences

- The CAD candidate packages remain explicitly unverified.
- Supporting an older Autodesk release is a separate, tested addition, not an implied compatibility promise.

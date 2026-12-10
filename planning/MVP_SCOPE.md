# MVP Scope — CivKit 0.1

> **Provenance:** Claude Opus 5.5 (`claude-opus-5-5`) · first drafted 2026-11-24 23:41 IST (as part of README.md) · last edited 2026-12-10 23:00 IST by Google Gemini (runtime model ID unavailable).

> **Status:** Accepted (D-3, D-7). Calculation set fixed 2026-11-25 after task 0.8: five calculations in, two deferred.

## 1. Goal of 0.1

A reliable foundation, not every utility: the engine, its contract, a small set of verifiable calculations,
DXF drawing analysis, and two interfaces (Python and MCP) that prove "one core, many interfaces".

## 2. Change from the original proposal

The proposal put core + AutoCAD + MCP + Python all in 0.1. AutoCAD is the riskiest piece and depends on a
proprietary host, so this scope moves the **AutoCAD plugin to 0.2** and puts **DXF-based drawing analysis**
in 0.1 instead. The plugin then reuses that analysis (ADR 0002).

## 3. In scope

**Engine**
- Units: conversion, parsing, dimensional validation ([API_DESIGN.md §7](../docs/API_DESIGN.md#7-units)).
- Geometry: polyline length, polygon area and centroid, arc length, bearing/distance between points.
- Contract: registry, JSON request/response, trace, warnings, versioned IDs.

**Calculations** (first-principles; reference cases only from open sources — D-18). Status as of 2026-11-25:

| Domain | Calculation | Open sources | Status |
|---|---|---|---|
| Quantities | Earthwork volume — average end area (incl. zero-end pyramid) | C1, C2 | ✅ In 0.1 |
| Quantities | Earthwork volume — prismoidal (general mid-area) | C2 covers only the pyramid case | Outside 0.1; implemented in 0.3.0-alpha.1 from a separate worked example |
| Fluids | Manning's equation for uniform open-channel flow | C5 | Known-depth calculation in 0.1; normal-depth inverse added in 0.3.0-alpha.1 |
| Structural | Simply supported, cantilever, overhanging, fixed-ended, and continuous beams (Stages 1–4) | C6–C8, C10–C20 | Base simply-supported outputs in 0.1; maxima in 0.3.0-alpha.1; Stages 1–4 added post-alpha on 2026-12-09 (D-29–D-32, ADRs 0017–0020) |
| Surveying | Levelling reduction (height of instrument; rise & fall), closure and adjustment | C4, C9 | ✅ In 0.1 |
| Surveying | Traverse closure and compass-rule (Bowditch) adjustment | C3 | ✅ In 0.1 |
| Geotechnical | Soil phase relationships | — | ❎ Deferred (later release) — no openly licensed worked example |

Case IDs (C1 …) refer to [REFERENCE_CASES.md](REFERENCE_CASES.md); sources to [REFERENCE_SOURCES.md](REFERENCE_SOURCES.md).

> **Implementation scope (D-20, [ADR 0009](decisions/0009-implementation-scope-0-1-calculations.md)):** this table is the accepted
> destination and is left as decided. What 0.1 actually implements for each calculation, limited to what the worked
> examples verify, is recorded in ADR 0009. Where the two differ, ADR 0009 records the narrowing.

**Drawing analysis (DXF, read-only)**
- Entity listing by layer; lengths and areas; drawing-unit consistency check; quantity schedule export (CSV/JSON).

**Interfaces**
- Python package exposing everything above.
- MCP server (stdio) exposing everything above.

## 4. Out of scope for 0.1

AutoCAD / Civil 3D plugin (0.2) · MATLAB · desktop app · SQLite · design-code checks · any drawing writes ·
temperature units · network features of any kind. General prismoidal earthwork was deferred from 0.1 and added in
0.3.0-alpha.1 after an openly licensed worked example was found. Soil phase relationships remain deferred (D-18).

## 5. Release scope and status

| Release | Adds | Status |
|---|---|---|
| 0.2.0 | `civkit-ffi`; AutoCAD 2027 plugin (read-only), reusing drawing analysis; Civil 3D extension | Released. Autodesk in-host verification deferred to a later CAD release; see [release notes](../docs/RELEASE_NOTES_v0.2.0.md). |
| 0.3.0-alpha.1 | Tauri desktop app; SQLite history; eleven registered calculations (plus post-alpha Stages 1–4 beams as 12th–15th) | Alpha released with 11 calculations; working tree holds 15 calculations (`P0-1`/`P1-1`/`P1-2` fixes applied 2026-12-10), updated Desktop UI (33 reference scenarios, human-review status badges, scoped trace/table hover, 15-calc previews), refreshed Autodesk 2027 CAD candidates, and verified MATLAB R2026a `-batch` suite. Human sign-off and live-host gates remain open ([SUNDAY_REVIEW_PACKET.md](SUNDAY_REVIEW_PACKET.md)); see [release notes](../docs/RELEASE_NOTES_v0.3.0-alpha.1.md). |
| 0.4+ | First design-code module (D-8); more domains and integrations |

Definition of done for 0.1: [ACCEPTANCE_CRITERIA.md](ACCEPTANCE_CRITERIA.md).

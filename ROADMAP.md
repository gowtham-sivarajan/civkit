# Roadmap

> **Provenance:** First drafted by Claude Opus 5.5 (`claude-opus-5-5`), 2026-11-24 23:41 IST — last edited 2026-12-11 IST.

What gets built, in what order. Task breakdown: [planning/IMPLEMENTATION_PLAN.md](planning/IMPLEMENTATION_PLAN.md).
Exit criteria for each phase: [planning/ACCEPTANCE_CRITERIA.md](planning/ACCEPTANCE_CRITERIA.md).

## Phases

| Phase | Objective | Main outputs | Release |
|---|---|---|---|
| **0** | Planning *(done — tag `plan-v1.0`)* | Decisions, API design, engineering standards, reference worked examples | — |
| **1** | Architecture and Rust core *(done — tag `phase-1-done`)* | Cargo workspace, `civkit-core` registry and contract, CI on Windows/macOS/Linux | — |
| **2** | Units, geometry, calculations, validation *(done — tag `phase-2-done`)* | civkit-units, civkit-geometry, the 0.1 calculation set with reference tests | — |
| **3** | Python bindings + local MCP server *(done — tag `phase-3-done`)* | `bindings/python`, `integrations/mcp`, cross-interface parity tests | — |
| **4** | Drawing model + DXF analysis *(released 2026-12-02)* | `civkit-drawing`: quantities, unit checks, schedules from DXF | [**0.1.0**](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.1.0) |
| **5** | AutoCAD / Civil 3D integration *(0.2.0 released; host verification deferred)* | `civkit-ffi`, AutoCAD 2027 plugin (read-only), Civil 3D extension | [**0.2.0**](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.2.0) |
| **6** | Standalone desktop app *(0.3 alpha released)* | Tauri 2 app with registry-generated forms, SQLite history, and DXF review | [**0.3.0-alpha.1**](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.3.0-alpha.1) |
| **7** | Expansion and community | Design codes, [MATLAB wrapper](integrations/matlab/README.md), more domains, external contributors | 0.4+ |

## Path to 0.1

1. Finish Phase 4: the analysis layer, decided in D-28 ([ADR 0016](planning/decisions/0016-drawing-analysis.md)):
   - done, in `civkit-geometry`: transformations, areas of regions with holes, and a bounded self-intersection
     check (bounding-box sweep with a work limit);
   - done, in `civkit-drawing`: bounded block and MINSERT expansion within the shared heap budget;
   - done, in `civkit-drawing`: quantities by layer (unsupported and invalid geometry named, never silently left
     out), drawing units, and the unit check;
   - done, in `civkit-drawing`: the JSON drawing report and the CSV schedule;
   - done: the report from Python (`civkit.drawing`) and MCP (`drawing.analyze`), with parity tests;
   - done: the measured heap check (A4) and fuzzing of read + analyse (A9); every analysis gate closed.
2. **Done:** 8 h 50 min of DXF fuzzing recorded through [Fuzz #21](https://github.com/gowtham-sivarajan/civkit/actions/runs/46135079651). The saved X2 backlog through Fuzz #35 has dispositions in the local replay log.
3. **Done:** fixture-wide quantity, unit-check and schedule parity passed in CI #40 and Python #25. The offline CI,
   dependency audits and disclaimer checks are part of the release validation. The [0.1.0 release notes](docs/RELEASE_NOTES_v0.1.0.md)
   list the artifacts and link to their checksums.
4. **Human reviews recorded 2026-11-29:** engineering review C1–C9 and D6 review of `registry.rs` plus `levelling.rs`;
   R1–R3 were fixed and regression-tested. On 2026-12-02, the maintainer approved F1–F5 DXF quantities and unit
   handling, all seven generated calculation pages, and the remaining calculation implementations after the beam fix. See
   [ACCEPTANCE_CRITERIA.md](planning/ACCEPTANCE_CRITERIA.md).
5. **Done:** tagged and published [`v0.1.0`](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.1.0) on
   2026-12-02 with a source archive, five Python wheels and their checksums.

## Path to 0.2

1. **Done.** Built the native C ABI and both Windows x64 plugins (rebuilt on 2026-12-11 with P0/P1-fixed `civkit_ffi.dll` and `.NET 10` managed assemblies, passing `CivKit.CadSmoke` F1–F5 and scripted AutoCAD 2027 `accoreconsole.exe` checks on F1–F4, native `MINSERT`, unsaved geometry, error handling, and missing-DLL diagnostics).
2. **Done.** Published the two Windows x64 ZIPs with their SHA-256 checksums in [release 0.2.0](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.2.0); working-tree candidate `-unverified` archives reflect the 2026-12-11 build.
3. **Deferred to a later CAD release.** Full interactive AutoCAD 2027 GUI, network-disabled host testing, and Civil 3D 2027 live in-host verification remain open.
   The [manual checklist](integrations/autocad/README.md#in-host-acceptance-checklist) keeps host items open; the candidate packages stay explicitly marked `-unverified`.

## Path to 0.3

1. **Implemented (15 calculations + P0/P1 engine fixes + refreshed Desktop UI and packaging).** The desktop app has registry-generated forms (15 calculations after Stages 1–4 of [beam expansion](planning/BEAM_TYPES_PROPOSAL.md): `cantilever` D-29, `overhanging` D-30, `fixed_ended` D-31, and `continuous` D-32), 33 reference scenarios (including `C17` and `C19`), human-review status badges (`C1–C9` vs pending review), SQLite history, DXF review, CSV export, complete equation traces with scoped multi-span hover highlighting and unit dropdowns, all-15-calc VS Code/MATLAB previews, Clippy-clean Tauri Rust backend, cross-platform integration staging, and verified MATLAB R2026a GUI workbench (`CivKit.mltbx` across all 15 calculations), VS Code `0.1.1` VSIX/Chromium, Jupyter 5-notebook, `civkit_idle`, rebuilt `civkit-mcp.exe`, and isolated-profile Windows WebView2 CDP E2E checks.
2. **Alpha released as 0.3.0-alpha.1 (pre-beam-expansion).** CI passed on Windows x64, macOS Intel and Apple Silicon, and Linux x64.
   [Installer downloads and architecture coverage](docs/RELEASE_NOTES_v0.3.0-alpha.1.md)
3. **Remaining checks and roadmap.** Complete bulk human engineering review (`C10–C20`, Dec 7 additions, and open decisions in [planning/SUNDAY_REVIEW_PACKET.md](planning/SUNDAY_REVIEW_PACKET.md)), distribute refreshed installers carrying all 15 calculations and UI updates, verify clean installs and offline workflow, finish accessibility and live VS Code VSIX checks, then sign and notarize the macOS package before tagging `0.3.0` (defer `0.4` calculation families until `0.3.0` sign-off closes). [Desktop acceptance criteria](planning/ACCEPTANCE_CRITERIA.md#phase-6--desktop-app)

## Changes from the original proposal

| Change | Why | Decision |
|---|---|---|
| Phase 0 (planning) added | Decide before building | — |
| Python moved from Phase 5 to Phase 3, beside MCP | Both are thin layers over the registry; Python is the fastest way to get engineers testing | D-4 (accepted) |
| Drawing model + DXF added as Phase 4 | Drawing analysis written once, testable in CI, usable without AutoCAD | D-12 (accepted) |
| AutoCAD plugin moved to 0.2 | Riskiest piece; depends on a proprietary host | D-3 (accepted) |
| SQLite deferred to Phase 6 | Only the desktop app needs it | D-14 (implemented in the desktop alpha) |

## Beyond 0.x

- Design-code modules, one code at a time (D-8).
- Other disciplines — mechanical, electrical — once the civil core is proven.
- Every phase ends with a git tag (`phase-1-done`, …) so the project can always roll back to a known-good point.

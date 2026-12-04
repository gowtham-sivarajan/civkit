# Roadmap

> **Provenance:** First drafted by Claude Opus 5.5 (`claude-opus-5-5`), 2026-11-24 23:41 IST — last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-04 16:53 IST.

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
| **5** | AutoCAD / Civil 3D integration *(implementation complete, awaiting final in-host reviews)* | `civkit-ffi`, AutoCAD 2027 plugin (read-only), Civil 3D extension | **0.2** · [Review candidates](release-candidates/v0.2.0-unverified/) |
| **6** | Standalone desktop app *(alpha installers built)* | Tauri 2 app with registry-generated forms, SQLite history, and DXF review | [0.3 desktop alpha](docs/RELEASE_NOTES_v0.3.0-alpha.1.md) |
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

1. **Done.** Built the native C ABI and both Windows x64 plugins. The Rust fixture parity tests and Windows managed
   interop smoke test passed.
2. **Done.** Staged the [review candidate ZIPs and SHA-256 checksums](release-candidates/v0.2.0-unverified/). See the
   [CAD integration guide](integrations/autocad/README.md) and [draft release notes](docs/RELEASE_NOTES_v0.2.0.md).
3. **Awaiting final review.** Complete the [in-host checklist](integrations/autocad/README.md#in-host-acceptance-checklist) in AutoCAD 2027
   and Civil 3D 2027 before tagging and publishing the release.

## Path to 0.3

1. **Alpha implemented.** The desktop branch has registry-generated forms, SQLite history, DXF review, CSV export,
   and local integration setup.
2. **Installer candidates built.** CI passed on Windows x64, macOS Intel and Apple Silicon, and Linux x64.
   [Installer downloads and architecture coverage](docs/RELEASE_NOTES_v0.3.0-alpha.1.md)
3. **Release checks pending.** Verify clean installs and the offline workflow, finish accessibility and in-host
   integration checks, then sign and notarize the macOS release package. [Desktop acceptance criteria](planning/ACCEPTANCE_CRITERIA.md#phase-6--desktop-app)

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

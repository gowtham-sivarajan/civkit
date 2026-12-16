# Implementation Plan

> **Provenance:** First drafted by Claude Opus 5.5 (`claude-opus-5-5`), 2026-11-24 23:41 IST · last edited 2026-12-10 23:00 IST by Google Gemini (runtime model ID unavailable).

> **Status:** Living document — tasks are ticked as they finish. Exit criteria: [ACCEPTANCE_CRITERIA.md](ACCEPTANCE_CRITERIA.md).

## Phase 0 — Planning *(done, tag `plan-v1.0`)*

| # | Task | Status |
|---|---|---|
| 0.1 | Write core plan, handover and original proposal into the repository; set up git | ✅ 2026-11-24 |
| 0.2 | Decide repository layout (D-15) and drawing model (D-12) | ✅ 2026-11-25 |
| 0.3 | Restructure documentation (D-16) | ✅ 2026-11-25 |
| 0.4 | Install and verify toolchain (Rust, VS 2026 C++/.NET, `.venv`, SQLite CLI, VS Code extensions) | ✅ 2026-11-25 |
| 0.5 | Decide name (D-1) and licence (D-2); add `LICENSE` | ✅ 2026-11-25 |
| 0.6 | Decide D-3, D-4, D-5, D-6, D-7 (+ D-18 open sources only) | ✅ 2026-11-25 |
| 0.7 | Finish [API_DESIGN.md](../docs/API_DESIGN.md) TBDs (contract, units) | ✅ 2026-11-25 — 9 resolutions accepted (D-19, ADR 0007) |
| 0.8 | For each 0.1 candidate, collect ≥1 worked example from an **open** source ([REFERENCE_SOURCES.md](REFERENCE_SOURCES.md)), record citation and numbers, re-derive independently; drop candidates with none | ✅ 2026-11-25 — 9 cases (C1–C9) re-derived; soil phase relationships and general prismoidal deferred; human engineering review deferred until product complete |
| 0.9 | Collect 3–5 licence-safe sample DXF drawings | ✅ 2026-11-25 — 5 own fixtures (CADCraft + ezdxf R12) + 2 ezdxf MIT samples; [tests/fixtures/dxf](../tests/fixtures/dxf/README.md) |
| 0.10 | Decide when to create the GitHub repository → public from day one (D-17) | ✅ 2026-11-25 |
| 0.12 | Create public GitHub repository, push history and tags, enable private vulnerability reporting | ✅ 2026-11-25 |
| 0.11 | Tag `plan-v1.0` | ✅ 2026-11-25 |

Dependencies: 0.7 needs 0.6 (D-5, D-6). 0.8 needs D-7. Phase 1 needs 0.5–0.12.

## Phase 1 — Architecture and Rust core

> Status 2026-11-25: ✅ steps 1–6 done. CI green on Windows, macOS and Linux with Rust 1.98 and stable ([run 45555065260](https://github.com/gowtham-sivarajan/civkit/actions/runs/45555065260)).
> Tag `phase-1-done` on the commit that records this.

1. Create Cargo workspace and empty crates per [ARCHITECTURE.md §2](../docs/ARCHITECTURE.md).
2. CI (GitHub Actions): build, test, `rustfmt`, `clippy` on Windows/macOS/Linux.
3. Dependency-rule check in CI.
4. `civkit-core`: descriptor types, registry, request/response, errors, warnings, trace.
5. One dummy calculation end to end, with a reference-case data file format.
6. Calculation template for contributors.

## Phase 2 — Units, geometry, calculations

Order agreed 2026-11-25. The units parser is infrastructure: it is finished and tested before any calculation uses it.

| Stage | Work | Exit condition | Status |
|---|---|---|---|
| 2A | `civkit-units`: quantity type, dimension algebra, named units and compound parser, ambiguity rejection, DMS and bearings ([API_DESIGN.md §7](../docs/API_DESIGN.md#7-units), D-19) | Explicit units; dimensional validation; ambiguity rejection; round-trip, property-based and rejection tests pass | ✅ 2026-11-25: implemented and reviewed; CI green on `b4f37e2` and on the internal-units follow-up `6d3d16a` |
| 2B | `civkit-geometry`: primitives needed by 0.1 | Documented coordinate and angle conventions, numerical tolerances, edge-case tests | ✅ 2026-11-25: specification accepted (D-22, [ADR 0010](decisions/0010-geometry-conventions.md)) after [review](GEOMETRY_SPEC_REVIEW.md); implemented in `8a93d58`, CI green; implementation items confirmed; CI green on the overflow-rule follow-up `bc06cb1` |
| 2C | The five 0.1 calculations, exactly as D-20 ([ADR 0009](decisions/0009-implementation-scope-0-1-calculations.md)) defines, one at a time | All applicable reference cases (C1–C9 and the extra beam case) pass | ✅ 2026-11-26: **all five D-20 families are implemented**, as seven registered calculations: Manning (C5), beam reactions, deflection and end slope (C6–C8), traverse (C3, [proposal](TRAVERSE_DESCRIPTOR_PROPOSAL.md)), levelling in three calculations (C4, C9, [proposal](LEVELLING_DESCRIPTOR_PROPOSAL.md)) and earthwork (C1, C2, [proposal](EARTHWORK_DESCRIPTOR_PROPOSAL.md)). D-23 (lists and choices) accepted, [ADR 0011](decisions/0011-list-and-choice-inputs.md). Every descriptor was proposed and accepted before its code (D-20 condition 4). The beam's maximum shear and moment are deferred from 0.1 (D-25, [ADR 0012](decisions/0012-validity-basis-and-beam-scope.md)). Committed and pushed as `948a49a`, CI green. Details: AI_HANDOVER.md |
| 2D | Integration and regression | Full test suite, dependency checks and cross-platform CI pass; tag `phase-2-done` | ✅ 2026-11-26: review done ([PHASE_2D_REVIEW.md](PHASE_2D_REVIEW.md)); CI green on `948a49a` (all nine jobs); D3 and D4 decided (D-24, D-25, [ADR 0012](decisions/0012-validity-basis-and-beam-scope.md)). Tag `phase-2-done` held until CI has checked the latest commit (the green run on `948a49a` predates D-24 and D-25), which waits for pushing to resume (the maintainer, 2026-11-26) |

Beam maximum shear and moment (D-25, [ADR 0012](decisions/0012-validity-basis-and-beam-scope.md)): originally deferred from 0.1 after the 2026-11-25 search. **Resolved 2026-12-07:** S19 provided a qualifying combined-load worked example (C10); maximum absolute shear and positive bending moment were added to `structural.beam.simply_supported` as outputs with stations.

Beam type expansion ([BEAM_TYPES_PROPOSAL.md](BEAM_TYPES_PROPOSAL.md)): **Stages 1–4 implemented 2026-12-09** — Stage 1 `structural.beam.cantilever` v1 (D-29, [ADR 0017](decisions/0017-cantilever-beam.md), `C11–C12`), Stage 2 `structural.beam.overhanging` v1 (D-30, [ADR 0018](decisions/0018-overhanging-beam.md), `C13–C14`), Stage 3 `structural.beam.fixed_ended` v1 (D-31, [ADR 0019](decisions/0019-fixed-ended-beam.md), `C15–C17`), and Stage 4 `structural.beam.continuous` v1 (D-32, [ADR 0020](decisions/0020-continuous-beam.md), `C18–C20`).

## Phase 3 — Python and MCP

**Phase 3: complete (2026-11-27).** Tag `phase-3-done` on `a94bf3f`, CI #19 and Python #4 green; every Phase 3
acceptance item is ticked with its evidence.

**Phase 3 preconditions: settled (2026-11-26).** D-13 ([ADR 0013](decisions/0013-mcp-sdk-and-surface.md)) and D-26 ([ADR 0014](decisions/0014-python-package.md)) are accepted; D-26 was the last open one. Phase 3 code can start, tests first. The D6 code review and human engineering review are bulk review gates after Phase 4 and before 0.1; they do not block Phase 3 coding.

- **D-13 accepted** (2026-11-26, [ADR 0013](decisions/0013-mcp-sdk-and-surface.md)): `rmcp` `=3.12.0` (updated to `=3.12.1` on 2026-12-09), stdio, both protocol eras. The MCP server is done only
  when its three gates pass in CI: **G1** real stdio calls from a 2026-07-28 client and a 2025-11-25 client; **G2**
  `check_descriptor` enforces MCP's tool-name rules (at most 128 characters, allowed set), tests first; **G3** in both
  eras, `structuredContent` equals `Registry::call_json`'s output and contract errors keep `isError` and their envelope.
- **Thin interfaces:** Python and MCP both go through the existing JSON contract (`Registry::call_json`), with parity
  checks against it. Nothing re-implements validation, units or the trace.
- **As API_DESIGN already says:** PyO3 and maturin for Python; MCP over stdio only and read-only; per-calculation and
  generic tools (`--tools both`, §10).
- **D-26 accepted** (2026-11-26, [ADR 0014](decisions/0014-python-package.md)): CPython 3.11–3.15; PyO3 `=0.30.1` with `abi3-py311`; maturin 1.16.0;
  five abi3 wheels (Windows x86-64, macOS x86-64 and ARM64, Linux x86-64 and ARM64, manylinux2014); thin Rust layer
  (`call_json`, `list_json`, `describe_json`, `version`). The Python package is done only when **P1** offline install
  and a call on all five targets, **P2** tests on 3.11–3.15, **P3** parity (success: `to_dict()` equals `call_json`;
  error: `CivKitError` fields and `.errors` equal the envelope), **P4** error details and **P5** no network pass in CI.
- **Checks to build:** wheels that install offline on Windows, macOS and Linux; real stdio MCP calls; list and choice
  inputs; units; trace fields; error `index`. Plus the planned notebooks and generated documentation pages (task 4 and
  ACCEPTANCE_CRITERIA §3).

1. `bindings/python`: PyO3 + maturin; generic `call`, `list`, `describe`; generated typed functions. **Code done
   (2026-11-27); gates pending CI:** 38 Python tests (API, P3 parity incl. error envelopes, P4, P5, stub drift) pass
   locally against an offline-installed Windows wheel; P1 on all five targets and P2 on 3.11–3.15 need the new
   `Python` workflow (`.github/workflows/python.yml`) to run green.
2. `integrations/mcp`: `rmcp` server, stdio, tools generated from descriptors, read-only annotations. **Code done
   (2026-11-27):** G1–G3 tests over real stdio in both eras pass locally and run in `ci.yml` (the crate is a workspace
   member); the dependency rule now also checks that `civkit-mcp` has no network crate. Checked with MCP Inspector
   2.16.0 and the Python MCP SDK 2.3.0 in both eras: every result equals `call_json`, no network endpoint. G1–G3
   are met when `ci.yml` is green with this code.
3. Parity tests across Rust, Python and MCP. **Written (2026-11-27):** `tests/parity/test_parity.py`, every reference
   case plus error and rounding cases through Rust `call_json` (`examples/call_json.rs`), the Python package and
   the MCP server in both eras, each in its own process, all read with Python's `json`. Passes locally; shown to
   fail (15 failures) without serde_json's `float_roundtrip`. Met when the `parity` job of `python.yml` is green.
4. Example notebooks in `integrations/jupyter`. **Done (2026-11-27):** three notebooks (getting started; surveying;
   beam and earthwork) from the published reference cases, stored without outputs; `test_notebooks.py` runs every
   code cell in each Python CI job. Executed in Jupyter locally; results match the sources.
5. Generated forms, typed functions and API docs show conditional requirements prominently, e.g. the beam's
   `point_load_position`, required only when `point_load > 0`. Such conditions stay in prose in 0.1 (D-23 §3.9).
   **Done for Phase 3 (2026-11-27):** the convention is "...; required when <condition>" at the end of an optional
   input's description; Python docstrings and the `.pyi` stub, MCP tool and input descriptions, and the generated
   pages (`docs/calculations`, `tools/gen_calc_docs.py`, drift-checked in CI) all show it. Forms are the Phase 6
   desktop app's and will read the same convention.

## Phase 4 — Drawing model and DXF → 0.1

**Current phase (from 2026-11-27).**

1. Evaluate existing Rust DXF crates vs own reader; decide (new decision record).
   **Decided (2026-11-27):** D-27, [ADR 0015](decisions/0015-dxf-reader.md): CivKit's own reader; `undxf` `=0.11.0` (updated to `=0.12.0` with `uncad-model =0.13.0` on 2026-12-09) as a
   test-only cross-check; a 512 MiB heap budget that every allocation reserves from; gates X1–X6 (fixtures,
   cross-check, budget accounting, budget exhaustion, malformed input, fuzzing).
2. `civkit-drawing`: neutral model, DXF import, limits. Tests first, to ADR 0015's gates X1–X6.
   **Reader written (2026-11-27):** X1 fixtures, X2 `undxf` cross-check, X3 budget accounting, X4 budget exhaustion and
   X5 malformed input pass locally (34 tests, plus property tests); X3 was shown to catch three accounting faults.
   In `main` as `241b44c` (2026-11-27): CI #23, Python #8 and Fuzz #1 green, so X6's 10-minute run has passed once. Review
   follow-ups are in `4e41e7a` (CI #24, Python #9 green). Fuzz #2: fuzzing green, its corpus cross-check red. ADR 0015
   amended (maintainer): X2 is strict on the fixtures and a curated well-formed corpus (`tests/well_formed/`) and
   reports-and-triages the fuzz corpus (triage log kept locally). Fuzz time: recorded in
   [ACCEPTANCE_CRITERIA.md](ACCEPTANCE_CRITERIA.md).
3. Analysis: entities by layer, lengths/areas, unit consistency, schedules (CSV/JSON). **Decided** (2026-11-27): D-28,
   [ADR 0016](decisions/0016-drawing-analysis.md) (all of [DRAWING_ANALYSIS_PROPOSAL.md](DRAWING_ANALYSIS_PROPOSAL.md) as
   recommended; seven implementation details confirmed), gates A1–A9. **Done**, tests first, each slice with planted
   faults caught:
   - `civkit-geometry`: `Affine2` and block placement, `region_area` (even-odd regions), the §8.7 bounding-box sweep
     with a work limit, linear polygon cleaning (GEOMETRY.md §8.7, §10, §11).
   - `civkit-drawing`: bounded block and MINSERT expansion in the shared budget (`expand`); quantities by effective
     layer, drawing units and the P1–P4 unit check (`measure`); the versioned JSON report and the CSV schedule
     (`report`: `analyze`, `analyze_dxf`, `to_json`, `to_csv`).
   - Geometry notes, "not supported in 0.1" (`NOT_SUPPORTED`) and "clients accept unknown warning codes" settled in
     API_DESIGN §5 and §13 (ADR 0010's deferred items).
4. Fuzzing; DXF fixtures; expose via Python and MCP. **Done:** `civkit.drawing.analyze` and `schedule_csv` (Python) and
   the read-only `drawing.analyze` tool behind `--drawing-root` (MCP), with parity for every DXF fixture; the fuzz
   target runs read + analyse + report + schedule (A9). **Done:** 8 h 50 min recorded through Fuzz #21; every fuzz
   step passed. The saved X2 disagreements through Fuzz #35 have recorded dispositions in the maintainer's local
   DXF cross-check log.
5. **Human review status:** engineering review C1–C9, D6 review of the shared registry and `levelling.rs`, and
   maintainer approval of the F1–F5 quantities, unit handling and seven generated calculation pages are recorded.
   The other calculation modules passed implementation checks and the maintainer approved them after the beam correction. See
   [ACCEPTANCE_CRITERIA.md](ACCEPTANCE_CRITERIA.md).
6. Release checks that need no reviewer. **Done 2026-11-28, green in CI #40 and Python #25 on `2ca2333`:** the disclaimer in every interface
   (Python documentation and display, MCP instructions and tool descriptions; no contract change) and the offline CI
   job (`cargo test --offline` with no network interface); `cargo-deny` advisories, licences, bans and sources are green
   in CI #40 / Python #25; fixture-wide quantity, unit-check and schedule parity is green in CI #40 / Python #25.
   `cargo-audit` 0.23.0 passed on both Rust lockfiles in CI #41. **Released 2026-12-02:** the frozen artifacts and
   their checksums are available from [`v0.1.0`](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.1.0).

Gate status (ADR 0015 X1–X6, ADR 0016 A1–A9) is kept in [ACCEPTANCE_CRITERIA.md](ACCEPTANCE_CRITERIA.md) §Phase 4.

## Phase 5 — AutoCAD / Civil 3D → 0.2

**Release 0.2.0 published.** On 2026-12-09, both Release x64 plugin pairs (`CivKit.AutoCAD.dll`, `CivKit.Civil3D.dll`, and `civkit_ffi.dll`) compiled against Autodesk AutoCAD 2027 managed references with zero warnings and passed `CivKit.CadSmoke` F1–F5 locally via VS 2026 Roslyn `csc.exe` on `.NET 10.0.12`. AutoCAD 2027 and Civil 3D 2027 live in-host verification remains explicitly deferred; the candidate packages keep the `-unverified` suffix until manual host checks pass.

1. `civkit-ffi` C ABI.
2. AutoCAD 2027 plugin (.NET 10): entity → neutral model translation, read-only commands, results display.
3. Civil 3D project referencing the AutoCAD shared project.
4. Manual in-host test checklist — deferred to a later CAD release; all live host acceptance items remain open.

## Phase 6 — Desktop app

**0.3.0-alpha.1 released; post-alpha engine, UI, and bundling updates landed 2026-12-10.** Tauri 2 hosts all 15 registry-generated calculation forms (including `cantilever`, `overhanging`, `fixed_ended`, and `continuous`), SQLite history, and the DXF plan and report workspace. Post-alpha work completed `P0-1`/`P1-1`/`P1-2` engine numerical fixes, Desktop `worksheet.js` / `reference-examples.json` updates (33 reference scenarios including `C17` and `C19`, human-review status badges for all 15 reviewed calculations (C1–C9 reviewed 2026-11-29; C10–C20 and Dec 7 additions reviewed OK 2026-12-16, with overhanging N-1 fix), scoped multi-span trace/table hover highlighting, conditional hints, all-15-calc VS Code & MATLAB previews, complete `PROSE_TEX`/equation traces and domain unit dropdowns), Desktop `src-tauri` Clippy/test cleanliness (`6 passed` locally), cross-platform wheel/MCP bundling support in `tools/package_desktop_integrations.py`, and CI hardening (`RUSTDOCFLAGS=-D warnings`, Desktop `cargo audit`, SHA-pinned CodeQL with JS/TS). The earlier [installer run](https://github.com/gowtham-sivarajan/civkit/actions/runs/47790699364) built the alpha Windows x64 setup, universal macOS DMG, and Linux x64 DEB and AppImage packages, and `0bbf64d` passed CI, Python, Desktop installers, CodeQL Advanced, and Fuzz workflows.

The [acceptance checklist](ACCEPTANCE_CRITERIA.md#phase-6--desktop-app) and bulk dossier ([SUNDAY_REVIEW_PACKET.md](SUNDAY_REVIEW_PACKET.md)) track human engineering review (`C10–C20` and Dec 7 additions), clean installs, offline and content
security policy checks, accessibility, live VS Code 15-calc VSIX verification, and macOS signing.
[Desktop alpha downloads](../docs/RELEASE_NOTES_v0.3.0-alpha.1.md)

### MATLAB interface

The [MATLAB adapter](../integrations/matlab/README.md) uses the Python package for registry discovery,
calculations, DXF reports, and CSV schedules. The integration directory includes a Live Editor example
and Windows host verification records (2026-12-03 CPython 3.12.14 parity and 2026-12-10 R2026a `-batch` verification across all 15 built-in calculations, `P0/P1` regressions, and `F1–F5`).

## Risks

| Risk | Impact | Mitigation |
|---|---|---|
| Scope too broad for a small team | Nothing ships | Narrow 0.1; AutoCAD to 0.2; phase exit criteria |
| Wrong engineering result | Loss of trust; potential harm | [ENGINEERING_STANDARDS.md](../docs/ENGINEERING_STANDARDS.md); versioned calculations; warnings; disclaimer |
| AutoCAD .NET runtime churn (.NET 8 → .NET 10) | Plugin breaks on new releases | Thin plugin; logic in Rust; start with 2027 only; per-version checklist |
| MCP specification changes | Integration rework | MCP isolated in `integrations/mcp`; pin SDK version per release |
| Rust is a barrier for engineering contributors | Few contributors | Templates; data-driven reference cases; review-only contributions |
| Single maintainer burnout | Project stalls | Small releases; clear docs; plan and checklist always current |
| Copyright in design-code material | Legal exposure | Cite clauses, implement equations, never paste code text |
| Hostile DXF files | Crashes, hangs | Parser limits and fuzzing ([SECURITY.md](../docs/SECURITY.md)) |

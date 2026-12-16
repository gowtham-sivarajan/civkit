# Acceptance Criteria

> **Provenance:** First drafted by Claude Opus 5.5 (`claude-opus-5-5`), 2026-11-24 23:41 IST — last edited 2026-12-10 23:00 IST by Google Gemini (runtime model ID unavailable).

> **Status:** Draft. The single source of truth for "done". [ROADMAP.md](../ROADMAP.md) and
> [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) point here.

## 1. Phase exit criteria

### Phase 0 — Planning
- [x] All **P0** decisions in [DECISIONS.md](DECISIONS.md) are Accepted (or explicitly deferred with a reason).
      *All P0 accepted as of D-19, 2026-11-25; D-8 – D-11, D-13, D-14 are P1.*
- [x] [API_DESIGN.md](../docs/API_DESIGN.md) has no remaining **TBD** for the contract (§3–§6) and units (§7).
      *Resolved 2026-11-25 (D-19, ADR 0007).*
- [x] The 0.1 calculation set is fixed (D-7), and **each calculation has ≥1 published worked example** collected
      (source, edition, page, inputs, expected outputs). *[REFERENCE_CASES.md](REFERENCE_CASES.md) C1–C9; prismoidal (general)
      and soil phase relationships deferred; human engineering review deferred until the product is complete.*
- [x] 3–5 licence-safe sample DXF drawings collected for fixtures. *[tests/fixtures/dxf](../tests/fixtures/dxf/README.md): F1–F5 (Apache-2.0) + 2 ezdxf samples (MIT); expected values independently checked.*
- [x] Toolchain installed and verified (Rust builds and links a test program; Python `.venv` works) — 2026-11-25.
- [x] Licence chosen and `LICENSE` added (Apache-2.0, 2026-11-25).
- [x] Public GitHub repository created and pushed; private vulnerability reporting enabled (2026-11-25).
- [x] Tag `plan-v1.0`. *2026-11-25 — Phase 0 complete.*

### Phase 1 — Architecture and Rust core
- [x] Cargo workspace builds in CI on Windows, macOS and Linux. *2026-11-25, commit 0e07eed, [run 45555065260](https://github.com/gowtham-sivarajan/civkit/actions/runs/45555065260): 9/9 jobs green (Rust 1.98 and stable).*
- [x] `civkit-core` registry and contract implemented; one dummy calculation runs end to end (request → response JSON).
      *2026-11-25: `math.demo.weighted_mean` (template), 23 tests incl. reference-case harness; local run with Rust 1.97.*
- [x] Dependency rule checked in CI; `rustfmt` and `clippy` clean. *Same run; also cargo-deny and DCO.*
- [x] Tag `phase-1-done`. *Exists locally (checked 2026-11-26).*

### Phase 2 — Units, geometry, calculations
- [x] Phase 2 implementation and technical checks are complete. Engineering review C1–C9, calculation implementation review, and generated calculation page review are recorded below. Technical findings are in [PHASE_2D_REVIEW.md](PHASE_2D_REVIEW.md). Validity and beam scope follow D-24 and D-25 ([ADR 0012](decisions/0012-validity-basis-and-beam-scope.md)).
- [x] Property tests for units and geometry pass. *7 in `civkit-units`, 6 in `civkit-geometry`; CI green on `6d3d16a` and `bc06cb1` (2026-11-25); traverse, levelling and earthwork add property tests of their own (2026-11-26, local).*
- [x] Tag phase-2-done. CI run #11 passed on commit 87fa3d2; the tag is present on GitHub (2026-11-26).

### Phase 3 — Python + MCP
- [x] `pip install` of the built wheel works offline on Windows, macOS, Linux. *(gate P1: Python #2 and #3 green, 2026-11-27: https://github.com/gowtham-sivarajan/civkit/actions/runs/45944436666, https://github.com/gowtham-sivarajan/civkit/actions/runs/45947335314)*
- [x] MCP server works with MCP Inspector and at least one MCP client, fully offline, stdio only. *(local check 2026-11-27: MCP Inspector 2.16.0 and the Python MCP SDK 2.3.0, both protocol eras, stdio; the server held no network endpoint (observed; Windows cannot block one process's network without firewall changes); details in AI_HANDOVER. Windows release executable smoke-checked 2026-12-04: initialize, tools/list and civkit_list over stdio; see [MCP setup and verification](../integrations/mcp/README.md).)*
- [x] MCP gates G1–G3 of [ADR 0013](decisions/0013-mcp-sdk-and-surface.md) pass in CI: both protocol eras, tool-name rules, round-trip equality with `Registry::call_json` including contract errors. *(CI #17 green on `0013681`, 2026-11-27: https://github.com/gowtham-sivarajan/civkit/actions/runs/45944436704)*
- [x] Python gates P1–P5 of [ADR 0014](decisions/0014-python-package.md) pass in CI: offline install and a call on all five targets, CPython 3.11–3.15, parity with `Registry::call_json` (errors field by field), error details, no network. *(Python #2 green on `0013681`, 2026-11-27: https://github.com/gowtham-sivarajan/civkit/actions/runs/45944436666)*
- [x] Parity test: identical JSON output via Rust, Python and MCP for every reference case. *(`tests/parity`; Python #3 green on `972e085`, 2026-11-27: https://github.com/gowtham-sivarajan/civkit/actions/runs/45947335314. Per-job listing was blocked by the API rate limit; the run concluded success, which requires every job, including the unconditional `parity` job on 3 OSes)*
- [x] Tag `phase-3-done`. *On `a94bf3f`, after CI #19 and Python #4 were green (2026-11-27): https://github.com/gowtham-sivarajan/civkit/actions/runs/45949501337, https://github.com/gowtham-sivarajan/civkit/actions/runs/45949501245*

### Phase 4 — Drawing model + DXF → **Release 0.1**
- [x] Quantity extraction, unit checks and schedule export pass on all DXF fixtures. *(Rust workspace tests passed in CI #40; Python #25's parity job passed on Windows, macOS and Linux. `tests/parity/test_parity.py` compares the drawing JSON and CSV schedule for every DXF fixture.)*
- [x] Human review of the [F1–F5 fixture quantities and unit handling](../tests/fixtures/dxf/README.md). *Approved by the maintainer on 2026-12-02 against CivKit `3c09668`, including the four F3 cautions and F5 MINSERT totals. X2 fuzz triage has its own acceptance item below.*
- [x] Drawing analysis gates A1–A9 of [ADR 0016](decisions/0016-drawing-analysis.md) pass in CI: fixtures, unit check, transforms, budget accounting, limits, no silent loss, region area, interface parity and safety, fuzzing of read + analyse. *(Status 2026-11-27, gate by gate. In CI: **A1** fixtures and **A2** unit check (`tests/quantities.rs`, `tests/unit_check.rs`); **A3** transforms and placements (`civkit-geometry/tests/transforms.rs`, `tests/expansion.rs`); **A4** heap within the shared budget (`tests/analysis_memory.rs`, CI #35 on `c233f4c`); **A7** region area and the §8.7 sweep (`tests/regions.rs`, `tests/sweep.rs`); **A8** parity Rust = Python = MCP for every DXF fixture and MCP path safety (CI #34, Python #19 on `cb87572`); **A9** the fuzz target runs read + analyse + report + schedule (Fuzz #14 on `22596a8`, first run green). **A5** (the four hostile cases end to end) and **A6** (every unsupported case named and counted) in `tests/gates_a5_a6.rs`, with earlier coverage in `tests/expansion.rs` and `tests/quantities.rs` (CI #37 and Python #22 on `0d79d2c`). All nine pass in CI.)*
- [x] DXF reader gates X1–X6 of [ADR 0015](decisions/0015-dxf-reader.md): fixtures, `undxf` cross-check, heap-budget accounting, budget exhaustion, malformed input, and fuzzing. *Strict X2 passed for seven fixtures and three curated drawings. The saved backlog through [Fuzz #35](https://github.com/gowtham-sivarajan/civkit/actions/runs/46924253483) contained 2,177 unique files. All 2,175 accepted-reader differences were recorded as malformed-input or encoding differentials. The other two files are clean HATCH refusals, verified by regression tests. Per-input evidence is kept in the maintainer's local DXF cross-check log and replay dispositions. Future fuzz runs remain in report-and-triage mode.*
- [x] DXF parser fuzzed for a defined minimum duration with no crashes: 10 minutes per CI run, and 8 hours in total recorded before 0.1, under the default heap budget (ADR 0015). *(Recorded total: 8 h 50 min through Fuzz #21 on `2ca2333`, 2026-11-28. From the A9 commit on, each run fuzzes read + analyse.)*
- [x] Everything in §2 holds. Tagged and published [`v0.1.0`](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.1.0) on 2026-12-02 at `dd2450a`, after [CI #56](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320119), [Python #41](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320071), [Fuzz #39](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320154) and [CodeQL #13](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320139) passed on that commit.

### Phase 5 — AutoCAD / Civil 3D → **Release 0.2**

**Release 0.2.0 published 2026-12-07. Autodesk in-host verification is deferred to a later CAD release.**

- [x] Rust FFI parity and managed smoke tests passed for F1–F5 against the x64 Windows 0.2.0 build on 2026-12-03.
  The managed test was compiled with Visual Studio's C# compiler and executed on .NET 10.
- [x] Both CAD candidate ZIPs were assembled and their SHA-256 digests, file lists and x64 binaries were
  verified. The Windows Python wheel installed offline and passed all 68 binding tests and 9 parity tests.
- [x] Both CAD projects built with .NET SDK 10.0.404 with zero warnings and errors after adding the Windows Desktop
  framework reference. The SDK build also passed the F1–F5 smoke test on Windows on 2026-12-03.
  The two unverified Windows x64 candidate ZIPs were packaged from the SDK build of `9b4d861`, with their
  contents and SHA-256 digests checked. [SDK build and packaging run](https://github.com/gowtham-sivarajan/civkit/actions/runs/47045909742).
- [x] Fresh `cargo-audit` and `cargo-deny` checks passed on 2026-12-03 for the Rust workspace and Python bindings.
  [CI audit job](https://github.com/gowtham-sivarajan/civkit/actions/runs/46951354325/job/144038156254) and
  [Python audit job](https://github.com/gowtham-sivarajan/civkit/actions/runs/46951354231/job/144038093151).
- [x] Published [CivKit 0.2.0](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.2.0) with the
  Windows x64 packages, SHA-256 checksums, and an explicit unverified-host notice.
- [x] Both CAD release plugin pairs (`CivKit.AutoCAD.dll`, `CivKit.Civil3D.dll`, and `civkit_ffi.dll`) compiled in
  Release x64 against installed Autodesk AutoCAD 2027 managed references with zero warnings and errors and passed
  `CivKit.CadSmoke` on F1–F5 locally on 2026-12-11 (rebuilt `civkit_ffi.dll` carrying P0/P1 engine fixes alongside
  VS 2026 Roslyn `csc.exe` on `.NET 10.0.12`; `release-candidates/v0.2.0-unverified/` refreshed while keeping its
  `-unverified` suffix). Scripted AutoCAD 2027 Core Console (`accoreconsole.exe`) checks also passed on F1–F4, native
  `MINSERT`, unsaved 10-unit geometry, error paths, missing native DLL diagnostic, `SECURELOAD=1` + `TRUSTEDPATHS`, and
  `CadSnapshots` cleanup (recording F5 `AcDbBlockReference` vs native `AcDbMInsertBlock` serialization differences);
  interactive AutoCAD GUI dialogs, network-disabled checks, and Civil 3D 2027 remain open.
- [ ] Plugin loads in AutoCAD 2027, runs read-only analysis on the open drawing, matches DXF results for the same drawing.
- [ ] [Manual in-host test checklist](../integrations/autocad/README.md#in-host-acceptance-checklist) completed and recorded, including Civil 3D 2027.

The two unchecked live host items above remain deferred and are not represented as passed in this release.

### Phase 6 — Desktop app → **0.3.0-alpha.1 released (post-alpha fixes in working tree)**

- [x] Registry-generated forms cover all fifteen calculations (`0.3.0-alpha.1` plus Stages 1–4 beams `cantilever`, `overhanging`, `fixed_ended`, and `continuous` added 2026-12-09 and `P0-1`/`P1-1`/`P1-2` engine fixes landed 2026-12-10). SQLite history reopens saved work and retains drawing CSV schedules. Desktop Rust `src-tauri` passes `cargo clippy --all-targets -- -D warnings` and `cargo test --locked --features custom-protocol` (6 passed), `equations.js` renders all 15 equation traces and calculation prose cleanly, `worksheet.js` surfaces all 33 reference scenarios (including `C17` & `C19`), human-review status badges for all 15 reviewed calculations, conditional input hints, and scoped multi-span hover highlighting, VS Code & MATLAB previews expose all 15 calculations, and unit dropdowns cover every domain unit across Desktop and VS Code.
- [x] Desktop build and four native tests passed per platform for the `0.3.0-alpha.1` tag. [Installer CI](https://github.com/gowtham-sivarajan/civkit/actions/runs/47809002767)
  uploaded Windows x64 setup, a universal macOS DMG, and Linux x64 DEB and AppImage packages with SHA-256 checksums; `tools/package_desktop_integrations.py` and `.github/workflows/desktop-installers.yml` now support cross-platform wheel/MCP bundling (refreshed installers still to be built).
- [x] Published [CivKit 0.3.0-alpha.1](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.3.0-alpha.1)
  with permanent Windows, macOS, and Linux installer downloads.
- [ ] On clean Windows, macOS, and Linux installs (with refreshed installers carrying all fifteen calculations and UI fixes), run all fifteen forms offline, review a DXF, save and reopen its CSV,
  and reopen the calculation and drawing history after restarting. Verify the content security policy and local assets. *(2026-12-11 Windows x64 WebView2 CDP isolated-profile verification passed all 15 forms, `F3` DXF + CSV export, SQLite restart reopen, strict CSP, and zero external requests on `civkit-desktop.exe`; clean-machine macOS/Linux installs and native OS file-picker interaction remain open.)*
- [ ] Finish keyboard, text scaling, reduced-motion, and screen-reader checks. See [Accessibility](../ACCESSIBILITY.md). *(2026-12-11 Windows WebView2 CDP audit passed keyboard `Tab` focus traversal, 216 accessible-named controls, 3 text sizes `16px–20px`, reduced-motion toggle, and `forced-colors` emulation; NVDA and VoiceOver audio screen-reader verification remain open.)*
- [x] Complete the initial live VS Code walkthrough. *Windows x64, VS Code 1.149.0 and the CivKit 0.2.0 wheel, 2026-12-04.
  The packaged VSIX loaded the Earthwork worksheet, ran the reference case and an edited request, showed a validation
  error, and returned a separate Markdown result for selected JSON. [VS Code verification](../integrations/vscode/README.md).*
- [ ] Run live VS Code extension verification over all fifteen calculations using `dist/python-editors/CivKit-VSCode.vsix` (rebuilt 2026-12-11 after P0/P1 engine fixes; bundles all 15 built-in calculations). *(2026-12-11: installed `0.1.1` VSIX passed `Code.exe` Extension Host activation/commands, bundled `engine.py` across all 15 calcs/33 scenarios, and headless Chromium CDP DOM testing on `ui/workbench.html`/`ui/workbench.js`; native OS Python file-picker click inside interactive VS Code remains manual.)*
- [ ] Build, sign, and test the Xcode source editor extension in Xcode on macOS.
- [ ] Sign and notarize the public macOS release package.

[Desktop alpha downloads and architecture coverage](../docs/RELEASE_NOTES_v0.3.0-alpha.1.md)

## 2. Release 0.1 — definition of done

- [x] Every calculation in [MVP_SCOPE.md](MVP_SCOPE.md) meets §3. Engineering review C1–C9, the generated page review and the maintainer's calculation implementation review are complete.
- [X] Python and MCP interfaces pass parity tests.
- [x] Offline CI job passes ([OFFLINE_POLICY.md](../docs/OFFLINE_POLICY.md)). *(2026-11-28: the `offline` job in
  `ci.yml` builds, then runs `cargo test --offline` for the whole workspace in a network namespace with no
  interfaces, and first proves that namespace cannot reach the network. Python's P1 and P5 already install and run the
  wheel offline. Passed in [CI #40](https://github.com/gowtham-sivarajan/civkit/actions/runs/46127442637) on `2ca2333`; Python #25 in [Python workflow #25](https://github.com/gowtham-sivarajan/civkit/actions/runs/46127442636) on the same commit.)*
- [x] `cargo-audit` / `cargo-deny` clean ([SECURITY.md](../docs/SECURITY.md)). *(`cargo-deny` advisory, licence, ban and source checks passed in [CI #41](https://github.com/gowtham-sivarajan/civkit/actions/runs/46232131199) and [Python #26](https://github.com/gowtham-sivarajan/civkit/actions/runs/46232131201); `cargo-audit` 0.23.0 passed against both Rust lockfiles in CI #41.)*
- [x] Every public calculation has a generated doc page.
- [x] Disclaimer shown in every interface ([ENGINEERING_STANDARDS §7](../docs/ENGINEERING_STANDARDS.md)), with no
  change to the JSON contract (D-13):
  - generated calculation pages and notebooks;
  - Python: the package and public API documentation, and the display of a `Result` or drawing report, Jupyter's rich
    display included;
  - MCP: the server instructions and every calculation, generic and drawing tool description.

  CivKit provides the MCP text to the client; whether a third-party client displays it is outside CivKit's control.
  *(2026-11-28: tests `tests/disclaimer.rs`, the MCP stdio test and `test_disclaimer.py` pass in [CI #40](https://github.com/gowtham-sivarajan/civkit/actions/runs/46127442637) and [Python #25](https://github.com/gowtham-sivarajan/civkit/actions/runs/46127442636)
  on `2ca2333`.)*
- [x] Release notes and [SHA-256 checksums](https://github.com/gowtham-sivarajan/civkit/releases/download/v0.1.0/SHA256SUMS.txt) published. The source archive and five Python wheels were built from the tagged commit. The [release wheel workflow](https://github.com/gowtham-sivarajan/civkit/actions/runs/46932671378) tested the wheels before upload. All seven public downloads, including the checksum file, matched the frozen files.

## 3. Per-calculation checklist

- [X] Descriptor complete: ID, version, inputs/outputs with dimensions, references, assumptions, and validity: a range
      with its cited basis, or an explicit statement that no reliable basis is established (D-24). Domain checks always apply.
- [X] ≥1 reference case: known input, documented method and assumptions, cited source, result within the source's printed precision.
- [X] Expected result **independently verified** (hand re-derivation or second source).
- [X] Edge cases: zero, validity-range limits, invalid inputs (correct error codes), alternative units.
- [x] Human review of all seven [generated calculation pages](../docs/calculations/README.md). *The maintainer approved review B on 2026-12-02 at `15142f4`, after confirming that the beam page shows both point-load deflection branches and the traverse page explains the leg CD erratum and the skipped source comparisons. The calculation code review and X2 fuzz triage are tracked separately.*
- [x] Human calculation implementation review recorded for every 0.1 calculation. D6 covers the shared registry and levelling. On 2026-12-02, the maintainer approved the remaining calculation modules after correction of the beam's false rejection of finite results. See [the follow-up record](PHASE_2D_REVIEW.md#7-calculation-implementation-follow-up).
- [x] Human engineering review of C1–C9 approved; see [REFERENCE_CASES.md](REFERENCE_CASES.md). *(Post-0.1 additions — the 2026-12-07 calculations, C10, and Stages 1–4 beam expansion `C11–C20` — were reviewed OK on 2026-12-16; overhanging support-load defect `N-1` was fixed and regression-tested.)*

## 4. Per-integration checklist

- [x] Execute the Jupyter drawing-review notebook in a live kernel. *On Windows x64 with CivKit 0.2.0, all three
  code cells ran and produced the F3 drawing report, its four expected cautions, and the CSV preview.
  [Jupyter verification](../integrations/jupyter/README.md).*

*(The generic per-integration gates below remain open until every shipping host package — Desktop installers, refreshed VS Code VSIX, AutoCAD 2027, Civil 3D 2027, MATLAB, MCP, and macOS/Xcode — completes verification on current artifacts.)*

- [ ] Uses only the public contract — no engine internals.
- [ ] Respects the dependency rule.
- [ ] Error and warning output shown to the user, not swallowed.
- [ ] Works offline.
- [ ] Shows the disclaimer.

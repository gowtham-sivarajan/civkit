# CivKit

**Engineering tools that work where engineers work.**

> **Provenance:** First drafted by Claude Opus 5.5 (`claude-opus-5-5`), 2026-11-24 23:41 IST — last edited 2026-12-10 23:00 IST by Google Gemini (runtime model ID unavailable).
>
> **Status:** Release 0.1 shipped the original seven calculations and `v0.3.0-alpha.1` shipped eleven. The working tree now has fifteen registered calculations — adding all four staged beam expansions from [planning/BEAM_TYPES_PROPOSAL.md](planning/BEAM_TYPES_PROPOSAL.md): Stage 1 `structural.beam.cantilever` (D-29), Stage 2 `structural.beam.overhanging` (D-30), Stage 3 `structural.beam.fixed_ended` (D-31), and Stage 4 `structural.beam.continuous` (D-32) — each tested against published reference cases (`P0-1`/`P1-1`/`P1-2` numerical edge fixes and regression tests landed 2026-12-10; review finding `N-1` for overhanging support-point loads fixed 2026-12-16; see [planning/SUNDAY_REVIEW_PACKET.md](planning/SUNDAY_REVIEW_PACKET.md)); human engineering review of the 2026-12-07 calculation expansion and Stages 1–4 beam expansion (`C10–C20`) was completed as reviewed OK on 2026-12-16. Package manifests are aligned to `0.3.0` for the pending stable release; rebuilt installers and live-host checks remain open. Calculations run from Rust, from the `civkit` Python package and from the `civkit-mcp` server (`cargo test --locked -p civkit-mcp` passes all 13 `stdio.rs` tests locally including directory-junction containment; Codex client setup is per-machine). [MCP setup and verification](integrations/mcp/README.md).
> [CivKit 0.1.0](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.1.0)
> provides Python wheels and a source archive. [Release notes](docs/RELEASE_NOTES_v0.1.0.md).
> **Phase 4** (drawing model and DXF) delivers release 0.1:
> - CivKit's own DXF reader is in `main` (D-27, [ADR 0015](planning/decisions/0015-dxf-reader.md)).
> - Drawing analysis is complete (D-28): geometry transforms and regions, bounded block/MINSERT expansion, quantities
>   and unit checks, and JSON/CSV reports, exposed in Rust, Python (`civkit.drawing`) and MCP (`drawing.analyze`, behind
>   `--drawing-root`).
> - Every analysis gate (ADR 0016 A1–A9) passes; A5 and A6 are closed with their own end-to-end tests.
> - Fixture-wide quantity, unit-check and schedule parity is green in CI; Rust `cargo-audit` and `cargo-deny` checks are green.
> - The 8-hour DXF fuzz requirement is met: 8 h 50 min through [Fuzz #21](https://github.com/gowtham-sivarajan/civkit/actions/runs/46135079651); every fuzz step passed.
>   The saved X2 disagreement backlog through Fuzz #35 has recorded dispositions.
> - Human reviews recorded 2026-11-29: engineering review of C1–C9, and D6 review of the shared registry and levelling; findings R1–R3 were fixed in `9744563` with regression tests.
> - The maintainer approved the F1–F5 DXF quantities and unit handling and all seven generated calculation pages.
>   The maintainer also approved the remaining calculation implementations after the beam correction. See [acceptance criteria](planning/ACCEPTANCE_CRITERIA.md).
> - The tagged `v0.1.0` commit passed [CI](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320119), [Python](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320071), [Fuzz](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320154) and [CodeQL](https://github.com/gowtham-sivarajan/civkit/actions/runs/46931320139).
> - Release prerequisites already green: the disclaimer is shown by every interface, and the whole test suite runs in CI with
>   networking disabled (both green in CI).
>
> **0.2.0 released:** Windows x64 AutoCAD 2027 and Civil 3D 2027 plugin packages are published (working-tree Release
> DLL pairs were rebuilt cleanly against installed AutoCAD 2027 managed references with updated `civkit_ffi.dll` and passed `CivKit.CadSmoke` F1–F5 on
> 2026-12-10). Their live Autodesk in-host verification remains explicitly deferred to a later CAD release; these packages
> carry the `-unverified` suffix until host checks pass. [Release notes and downloads](docs/RELEASE_NOTES_v0.2.0.md).
>
> **0.3.0-alpha.1 released (post-alpha UI, engine, and packaging updates in working tree):** Desktop installers are available for Windows x64,
> macOS Intel and Apple Silicon, and Linux x64 (`v0.3.0-alpha.1` predates Stages 1–4 beam expansion, the 2026-12-10
> `P0-1`/`P1-1`/`P1-2` numerical edge fixes, and the Desktop UI updates adding 33 reference scenarios, human-review status badges, scoped multi-span trace hover, and all-15-calc VS Code/MATLAB previews). Refreshed installers, clean-machine and
> offline acceptance, full accessibility checks, live VS Code VSIX verification across all 15 calculations, the signed Xcode test, and macOS package signing and notarization
> remain open for a later stable release. [Downloads and verification](docs/RELEASE_NOTES_v0.3.0-alpha.1.md).
>
> Exit criteria and release evidence: [planning/ACCEPTANCE_CRITERIA.md](planning/ACCEPTANCE_CRITERIA.md).

CivKit is a free, open-source, offline-first engineering toolkit. It brings reliable civil-engineering
calculations, unit handling and drawing analysis into the tools engineers already use — AutoCAD / Civil 3D,
MATLAB, Jupyter, AI assistants (via the Model Context Protocol) — plus a small standalone desktop app.

**One computational core. Many thin interfaces.** A calculation is written once, in Rust, and becomes
available in every interface with the same inputs, the same results and the same explanation.

---

## Principles

- **Free and open source** — no subscriptions, no mandatory paid APIs, no proprietary cloud dependency.
- **Local-first** — works offline; no accounts, no servers, no telemetry, no licence checks. See [docs/OFFLINE_POLICY.md](docs/OFFLINE_POLICY.md).
- **Checkable results** — every result carries its units, steps, references, assumptions and warnings. See [docs/ENGINEERING_STANDARDS.md](docs/ENGINEERING_STANDARDS.md).
- **Extensible** — documented APIs, independent modules, contributions welcome. See [CONTRIBUTING.md](CONTRIBUTING.md).

---

## Documentation map

| Where | File | What it answers |
|---|---|---|
| Root | `README.md` | What is this project and where is everything? |
| | [`ROADMAP.md`](ROADMAP.md) | What gets built, in what order? |
| | [`CONTRIBUTING.md`](CONTRIBUTING.md) | How do I set up, work with git, and contribute? |
| | [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) | How we treat each other; how to report a problem privately. |
| | [`ACCESSIBILITY.md`](ACCESSIBILITY.md) | Accessibility commitments, known limits, reporting barriers. |
| `docs/` — *how the software works and the rules it follows (changes slowly)* | [`ARCHITECTURE.md`](docs/ARCHITECTURE.md) | How is the system structured? |
| | [`API_DESIGN.md`](docs/API_DESIGN.md) | Calculation contract, units format, the drawing report, FFI, Python and MCP surfaces. |
| | [`GEOMETRY.md`](docs/GEOMETRY.md) | Geometry conventions: axes, angles, tolerances, degeneracy, length, area, transformations, regions (accepted: D-22, D-28). |
| | [`ENGINEERING_STANDARDS.md`](docs/ENGINEERING_STANDARDS.md) | What must every calculation meet to be trusted? |
| | [`OFFLINE_POLICY.md`](docs/OFFLINE_POLICY.md) | What may and may not touch the network? |
| | [`SECURITY.md`](docs/SECURITY.md) | Threat model, supply chain, reporting a vulnerability. |
| | [Desktop alpha notes](docs/RELEASE_NOTES_v0.3.0-alpha.1.md) | Installer downloads, supported architectures, and test status. |
| | [`calculations/`](docs/calculations/README.md) | One generated page per calculation: inputs, method, limits, references, worked example. |
| `integrations/` — *interfaces* | [`mcp/`](integrations/mcp/README.md) | The MCP server: tools, protocol versions, client set-up. |
| | [`jupyter/`](integrations/jupyter/README.md) | Example notebooks for the Python package. |
| | [`matlab/`](integrations/matlab/README.md) | MATLAB wrapper, offline setup, and Live Editor example. |
| | [`vscode/`](integrations/vscode/README.md) | Offline VS Code extension workbench and setup. |
| | [`xcode/`](integrations/xcode/README.md) | macOS Xcode Source Editor extension bundle. |
| | [`autocad/`](integrations/autocad/README.md) | AutoCAD and Civil 3D installation and in-host acceptance checks. |
| `planning/` — *how we get there (changes often)* | [`SUNDAY_REVIEW_PACKET.md`](planning/SUNDAY_REVIEW_PACKET.md) | Bulk human engineering & release review packet (`C10–C20`, Dec 7 additions, docs, open decisions, host gates). |
| | [`MVP_SCOPE.md`](planning/MVP_SCOPE.md) | What is in and out of 0.1? |
| | [`IMPLEMENTATION_PLAN.md`](planning/IMPLEMENTATION_PLAN.md) | Tasks per phase, dependencies, risks. |
| | [`ACCEPTANCE_CRITERIA.md`](planning/ACCEPTANCE_CRITERIA.md) | When is a phase, release or calculation "done"? |
| | [`DECISIONS.md`](planning/DECISIONS.md) | Every decision and its status; records in `planning/decisions/`. |
| | [`REFERENCE_SOURCES.md`](planning/REFERENCE_SOURCES.md) | Openly licensed sources for reference cases. |
| | [`REFERENCE_CASES.md`](planning/REFERENCE_CASES.md) | Collected worked examples, re-derivations, source errata, 0.1 coverage. |
| | [`PHASE_2D_REVIEW.md`](planning/PHASE_2D_REVIEW.md) | Phase 2 integration and regression review: checks, findings, and the 2026-11-29 human-review status. |
| | [`CODE_REVIEW_D6.md`](planning/CODE_REVIEW_D6.md) | Record of the supervised D6 review (`registry.rs`, `levelling.rs`), findings and fixes. |
| | [`MCP_SDK_PROPOSAL.md`](planning/MCP_SDK_PROPOSAL.md) | D-13: the MCP SDK, its pinned version and how the contract maps onto MCP (accepted, ADR 0013). |
| | [`PYTHON_BINDINGS_PROPOSAL.md`](planning/PYTHON_BINDINGS_PROPOSAL.md) | D-26: Python versions, wheels and the thin binding layer (accepted, ADR 0014). |
| | [`DXF_READER_PROPOSAL.md`](planning/DXF_READER_PROPOSAL.md) | D-27: CivKit's own DXF reader, its limits and heap budget (accepted, ADR 0015). |
| | [`DRAWING_ANALYSIS_PROPOSAL.md`](planning/DRAWING_ANALYSIS_PROPOSAL.md) | D-28: drawing analysis: expansion, transformations, quantities, unit check, schedules, warnings (accepted, ADR 0016). |
| | [`EARTHWORK_DESCRIPTOR_PROPOSAL.md`](planning/EARTHWORK_DESCRIPTOR_PROPOSAL.md) | The earthwork calculation's descriptor (accepted; implemented in Phase 2, D-20). |
| | [`LEVELLING_DESCRIPTOR_PROPOSAL.md`](planning/LEVELLING_DESCRIPTOR_PROPOSAL.md) | The levelling calculations' descriptors (accepted; implemented in Phase 2, D-20). |
| | [`TRAVERSE_DESCRIPTOR_PROPOSAL.md`](planning/TRAVERSE_DESCRIPTOR_PROPOSAL.md) | The traverse calculation's descriptor (accepted; implemented in Phase 2, D-20). |
| | [`COMPETITIVE_LANDSCAPE.md`](planning/COMPETITIVE_LANDSCAPE.md) | Who else is building this, licences, gaps, naming risks (research, 2026-11-25). |
| | [`FEATURE_PROPOSALS.md`](planning/FEATURE_PROPOSALS.md) | Feature ideas from that research, scored; none accepted. |
| | [`ORIGINAL_PROPOSAL.md`](planning/ORIGINAL_PROPOSAL.md) | The original concept proposal, unchanged. |
| `tests/` | [`fixtures/dxf/README.md`](tests/fixtures/dxf/README.md) | Sample drawings and their exact expected values. |

**New to the project?** README → ARCHITECTURE → ROADMAP.
**Resuming work?** Start with [planning/IMPLEMENTATION_PLAN.md](planning/IMPLEMENTATION_PLAN.md) and
[planning/ACCEPTANCE_CRITERIA.md](planning/ACCEPTANCE_CRITERIA.md).

---

## Repository layout

```
CivKit/
├── README.md  ROADMAP.md  CONTRIBUTING.md  CODE_OF_CONDUCT.md  ACCESSIBILITY.md
├── .github/         CI workflows, Dependabot, issue forms, pull request template
├── docs/            stable design documents
├── planning/        plans, decisions, handover (decision records in planning/decisions/)
├── Cargo.toml       Rust workspace
├── crates/          the engine — never depends on anything outside crates/
├── bindings/        python/ — the `civkit` Python package (PyO3; its own Cargo workspace)
├── integrations/    mcp/, jupyter/, matlab/, vscode/, xcode/, autocad/, civil3d/
├── tests/           reference cases (tests/reference/), Rust/Python/MCP parity (tests/parity/),
│                    DXF fixtures (tests/fixtures/dxf/)
├── tools/           repository scripts: dependency rule, calculation-page generator
└── apps/            desktop/ (released as 0.3.0-alpha.1)
```

Details and the dependency rule: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

---

## Licence

Copyright 2026 Gowtham and CivKit contributors.
Licensed under the [Apache License, Version 2.0](LICENSE) (D-2).

## Disclaimer

CivKit results support, and do not replace, the judgement of a qualified engineer.

Every interface shows this sentence: the generated calculation pages, the notebooks, the Python package (its
documentation and the display of results) and the MCP server (its instructions and every tool description). See
[docs/ENGINEERING_STANDARDS.md §7](docs/ENGINEERING_STANDARDS.md).

# CivKit 0.1.0 - Draft Release Notes

> **Provenance:** Drafted by OpenAI Codex (GPT-6; runtime model ID unavailable), 2026-11-29 11:32 IST; last edited by OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), 2026-12-02 22:28 IST.

> **Status:** Draft; not a published release. The engineering review of C1–C9 and D6 review of `registry.rs` and
> `levelling.rs` were recorded on 2026-11-29. Remaining review scopes and the X2 review outcome are listed in
> [ACCEPTANCE_CRITERIA.md](../planning/ACCEPTANCE_CRITERIA.md). The version tag and final checksums follow closure of
> those gates and a frozen release build.

## Summary

CivKit 0.1 brings the Rust calculation engine to Python and a local MCP server, and adds read-only quantity analysis
for supported DXF drawings. The interfaces share the same calculation and drawing contracts; the engine and tests work
offline.

## Included

- Seven registered calculations across fluids, structural, surveying and earthwork quantity workflows.
- Unit-aware inputs and outputs, validation, trace information, warnings and machine-readable results.
- The `civkit` Python package, with generic and typed calculation calls plus drawing analysis and CSV schedules.
- A stdio MCP server for local AI clients, with calculation and drawing tools backed by the same Rust contract.
- A bounded DXF reader and drawing analysis for supported files: quantities by layer, drawing-unit checks, JSON
  reports and CSV schedules. Unsupported or invalid geometry is named and reported rather than silently measured.
- CI coverage for the Rust workspace, Python bindings, Rust/Python/MCP parity and offline execution.

## Scope and limitations

- DXF analysis is read-only and covers the supported entity subset; it does not edit drawings or read DWG files.
- The AutoCAD/Civil 3D integration and standalone desktop app are not part of 0.1; they are later roadmap phases.
- The Python package and Rust crates are not published to PyPI or crates.io in this draft.
- The recorded human reviews cover C1–C9 engineering, the D6 registry/levelling scope, F1–F5 DXF quantities
  and unit handling, and all seven generated calculation pages. The saved X2 backlog through Fuzz #35 was reviewed.
  The maintainer approved the remaining calculation implementations after correcting the beam's false rejection
  of finite results at high stiffness.

## Release artifacts

The final source/package artifacts and their SHA-256 checksums will be listed here after human review and the release
build are complete.

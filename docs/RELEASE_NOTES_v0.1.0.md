# CivKit 0.1.0 - Draft Release Notes

> **Provenance:** Drafted by OpenAI Codex (GPT-6, gpt-6), 2026-11-29 11:32 IST.

> **Status:** Draft for the planned human reviews. This is not a published release. The version tag and final artifact
> checksums follow reviewer sign-off and a frozen release build.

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
- Human code and engineering reviews are still required before the 0.1 release is approved.

## Release artifacts

The final source/package artifacts and their SHA-256 checksums will be listed here after human review and the release
build are complete.

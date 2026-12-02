# CivKit 0.1.0

> **Provenance:** Drafted by OpenAI Codex (GPT-6; runtime model ID unavailable), 2026-11-29 11:32 IST; last edited by OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), 2026-12-02 22:34 IST.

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
- Distribution for 0.1.0 is through GitHub Releases.
- The recorded human reviews cover C1–C9 engineering, the D6 registry/levelling scope, F1–F5 DXF quantities
  and unit handling, and all seven generated calculation pages. The saved X2 backlog through Fuzz #35 was reviewed.
  The maintainer approved the remaining calculation implementations after correcting the beam's false rejection
  of finite results at high stiffness.

## Release artifacts

Download the artifacts and `SHA256SUMS.txt` from the [GitHub release](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.1.0).

- `civkit-0.1.0-source.tar.gz` contains the Rust workspace, MCP server, Python sources, notebooks and documentation.
- Five `civkit-0.1.0-cp311-abi3` wheels cover standard CPython 3.11–3.15 on Windows x86-64, macOS Intel and Apple
  silicon, and Linux x86-64 and ARM64 (manylinux2014).

Install the wheel for your platform from a local file using `python -m pip install --no-index --no-deps PATH_TO_WHEEL`.
Build the MCP server from the source tree with `cargo build --release --locked -p civkit-mcp`.

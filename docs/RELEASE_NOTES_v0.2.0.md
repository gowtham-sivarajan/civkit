# CivKit 0.2.0

> **Provenance:** last edited by OpenAI Codex (GPT-6.2 Sol, gpt-6.2-sol), 2026-12-07.
>
> Released 2026-12-07. This release publishes the Windows x64 AutoCAD and Civil 3D plugin packages.

## Autodesk host verification is deferred

The plugin packages are published as explicitly **unverified in AutoCAD and Civil 3D**. Their in-host verification
is deferred to a later CAD release. The packages passed Rust FFI parity tests, the managed interop smoke test on
DXF fixtures F1–F5, .NET SDK builds, and checksum and package-content checks. No AutoCAD or Civil 3D host acceptance
test has been performed. The manual checklist remains open in the
[CAD integration guide](../integrations/autocad/README.md#in-host-acceptance-checklist).
The packages were built from [commit `9b4d861`](https://github.com/gowtham-sivarajan/civkit/commit/9b4d861c464b8c50d21d0cc95c5b705837cd3018)
in [SDK packaging run 47045909742](https://github.com/gowtham-sivarajan/civkit/actions/runs/47045909742).

The plugins implement read-only drawing analysis for AutoCAD 2027 and Civil 3D 2027 on x64 Windows. Each plugin
passes an ASCII DXF snapshot of the active drawing to the Rust engine, displays quantities and unit warnings, and
provides JSON drawing reports and CSV quantity schedules. Host-side behavior remains unverified until the deferred
checks are completed.

| Command | Intended result |
|---|---|
| `CIVKITANALYZE` | Show model-space plan quantities, drawing units and warnings. |
| `CIVKITREPORT` | Export a JSON report to a new file. |
| `CIVKITSCHEDULE` | Export a CSV schedule to a new file. |

Dedicated analysis of Civil 3D surfaces, corridors and alignments is outside this release.

## Downloads

These downloads retain “unverified” in their filenames so the verification status is visible wherever they are shared.

| Platform | Download | SHA-256 |
|---|---|---|
| AutoCAD 2027, Windows x64 | [AutoCAD plugin ZIP](https://github.com/gowtham-sivarajan/civkit/releases/download/v0.2.0/civkit-0.2.0-autocad-windows-x64-unverified.zip) | `6ca54e4f19572ba0d707f1203fdc4dc6e82b6767b4536d6a020f9dd2cc160fa7` |
| Civil 3D 2027, Windows x64 | [Civil 3D plugin ZIP](https://github.com/gowtham-sivarajan/civkit/releases/download/v0.2.0/civkit-0.2.0-civil3d-windows-x64-unverified.zip) | `3cc59d32d349622a32dbf2cbdaf4e07bb9614c674a73bd8e96e3cfab177c6745` |
| Both packages | [SHA256SUMS.txt](https://github.com/gowtham-sivarajan/civkit/releases/download/v0.2.0/SHA256SUMS.txt) | — |

Extract the ZIP for the intended host and keep the DLLs together. See the
[CAD integration guide](../integrations/autocad/README.md) for loading instructions and the still-open host checklist.
The source archive and all assets are available from the
[GitHub 0.2.0 release](https://github.com/gowtham-sivarajan/civkit/releases/tag/v0.2.0).

## Other interfaces

The same engine serves standalone DXF analysis from Python and MCP. The CAD integrations use a local snapshot of the
active drawing, including unsaved geometry, and report unsupported geometry. Results support, and do not replace,
the judgement of a qualified engineer.

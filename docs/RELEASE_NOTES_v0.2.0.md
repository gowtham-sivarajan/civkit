# CivKit 0.2.0

> **Provenance:** last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-04 16:53 IST.

> **Implementation complete. Awaiting final reviews.** The candidate DLLs are built and the final
> in-host acceptance checks in AutoCAD 2027 and Civil 3D 2027 are pending.

CivKit 0.2 adds read-only drawing analysis in AutoCAD and Civil 3D 2027 on x64 Windows. Each plugin passes an ASCII
DXF snapshot of the active drawing to the existing Rust engine. The plugin shows quantities and unit warnings in the
command window, and exports the JSON drawing report and CSV quantity schedule.

| Command | Result |
|---|---|
| `CIVKITANALYZE` | Show model-space plan quantities, drawing units and warnings. |
| `CIVKITREPORT` | Export a JSON report to a new file. |
| `CIVKITSCHEDULE` | Export a CSV schedule to a new file. |

The same engine also serves standalone DXF analysis from Python and MCP. The CAD integrations use a local snapshot
of the active drawing, including unsaved geometry. Results cover supported DXF geometry and report omissions. Dedicated
analysis of Civil 3D surfaces, corridors and alignments is outside this release.

## CAD distribution

The candidate architecture is Windows x64 for both Autodesk hosts. The 0.3 desktop installer matrix is
documented in the [desktop alpha notes](RELEASE_NOTES_v0.3.0-alpha.1.md).

The [unverified candidate builds](../release-candidates/v0.2.0-unverified/) are available for testing. The
following filenames are for the eventual release.

- `civkit-0.2.0-autocad-windows-x64.zip` contains the AutoCAD plugin and native CivKit DLL.
- `civkit-0.2.0-civil3d-windows-x64.zip` contains the Civil 3D plugin and the same native DLL.
- `SHA256SUMS.txt` records SHA-256 digests for the release downloads.

Extract the ZIP for your host and keep the DLLs together. See the [CAD integration guide](../integrations/autocad/README.md)
for loading instructions and the acceptance checklist.

CivKit results support, and do not replace, the judgement of a qualified engineer.

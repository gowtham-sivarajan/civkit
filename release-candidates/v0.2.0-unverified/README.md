# CivKit 0.2.0 Windows candidates

> **Provenance:** First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 00:41 IST — last edited 2026-12-10 19:00 IST by Google Gemini (runtime model ID unavailable).

> CivKit 0.2.0 is released. These packages are explicitly **unverified in AutoCAD and Civil 3D**. Their in-host
> verification is deferred to a later CAD release. The filenames preserve this status.

The tagged `v0.2.0` GitHub Release archives contain Windows x64 binaries built with .NET SDK 10.0.404 from commit
[`9b4d861`](https://github.com/gowtham-sivarajan/civkit/commit/9b4d861c464b8c50d21d0cc95c5b705837cd3018).
See the [release notes](../../docs/RELEASE_NOTES_v0.2.0.md) for the frozen release downloads and checksums.

The working-tree ZIPs and [SHA256SUMS.txt](SHA256SUMS.txt) here were refreshed locally on 2026-12-10 from Release x64
builds compiled with zero warnings and errors via VS 2026 Roslyn `csc.exe` on `.NET 10.0.12` against the installed
Autodesk AutoCAD 2027 managed references (`AcCoreMgd.dll`, `AcDbMgd.dll`, `AcMgd.dll`) paired with the rebuilt
`target/release/civkit_ffi.dll` and verified through `CivKit.CadSmoke` on DXF fixtures F1–F5. No live AutoCAD or
Civil 3D host acceptance check has been performed. See the
[acceptance checklist](../../integrations/autocad/README.md#in-host-acceptance-checklist).

| File | Contents |
|---|---|
| [AutoCAD unverified release ZIP](civkit-0.2.0-autocad-windows-x64-unverified.zip) | AutoCAD 2027 plugin and native CivKit DLL |
| [Civil 3D unverified release ZIP](civkit-0.2.0-civil3d-windows-x64-unverified.zip) | Civil 3D 2027 plugin and native CivKit DLL |
| [SHA256SUMS.txt](SHA256SUMS.txt) | SHA-256 digests for these two ZIPs |

See the [release notes](../../docs/RELEASE_NOTES_v0.2.0.md) and
[acceptance checklist](../../integrations/autocad/README.md#in-host-acceptance-checklist).
For standalone desktop packages, see the [0.3 alpha release notes and downloads](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md).

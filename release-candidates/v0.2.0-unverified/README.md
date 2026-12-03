# CivKit 0.2.0 Windows candidates

> **Provenance:** First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 00:41 IST — last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 11:12 IST.

> **UNVERIFIED IN AUTOCAD AND CIVIL 3D. CivKit 0.2.0 is unreleased.** These ZIPs are for testing.

The native ABI and the Windows managed smoke test passed on DXF fixtures F1–F5. These ZIPs contain the
assemblies built with Visual Studio's C# compiler. The subsequent .NET SDK build passed with zero warnings
and errors and also passed the interop smoke test. Fresh Rust and Python dependency audits passed.
In-host acceptance checks for AutoCAD 2027 and Civil 3D 2027 are pending.
[SDK build and binaries](https://github.com/gowtham-sivarajan/civkit/actions/runs/47044246398).

| File | Contents |
|---|---|
| [AutoCAD candidate ZIP](civkit-0.2.0-autocad-windows-x64-unverified.zip) | AutoCAD 2027 plugin and native CivKit DLL |
| [Civil 3D candidate ZIP](civkit-0.2.0-civil3d-windows-x64-unverified.zip) | Civil 3D 2027 plugin and native CivKit DLL |
| [SHA256SUMS.txt](SHA256SUMS.txt) | SHA-256 digests for these two ZIPs |

See the [draft release notes](../../docs/RELEASE_NOTES_v0.2.0.md) and
[acceptance checklist](../../integrations/autocad/README.md#in-host-acceptance-checklist).

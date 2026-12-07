# CivKit 0.2.0 Windows candidates

> **Provenance:** First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 00:41 IST — last edited by OpenAI Codex (GPT-6.2 Sol, `gpt-6.2-sol`), 2026-12-07.

> CivKit 0.2.0 is released. These packages are explicitly **unverified in AutoCAD and Civil 3D**. Their in-host
> verification is deferred to a later CAD release. The filenames preserve this status.

These ZIPs contain the Windows x64 binaries built with .NET SDK 10.0.404 from commit
[`9b4d861`](https://github.com/gowtham-sivarajan/civkit/commit/9b4d861c464b8c50d21d0cc95c5b705837cd3018).
Both plugin builds completed with zero warnings and errors, and the Windows managed smoke test passed
on DXF fixtures F1–F5. Fresh Rust and Python dependency audits passed. No Autodesk host acceptance check has been
performed. See the [release notes](../../docs/RELEASE_NOTES_v0.2.0.md) for scope, downloads, checksums, and status.
[SDK build and packaging run](https://github.com/gowtham-sivarajan/civkit/actions/runs/47045909742).

| File | Contents |
|---|---|
| [AutoCAD unverified release ZIP](civkit-0.2.0-autocad-windows-x64-unverified.zip) | AutoCAD 2027 plugin and native CivKit DLL |
| [Civil 3D unverified release ZIP](civkit-0.2.0-civil3d-windows-x64-unverified.zip) | Civil 3D 2027 plugin and native CivKit DLL |
| [SHA256SUMS.txt](SHA256SUMS.txt) | SHA-256 digests for these two ZIPs |

See the [release notes](../../docs/RELEASE_NOTES_v0.2.0.md) and
[acceptance checklist](../../integrations/autocad/README.md#in-host-acceptance-checklist).
For standalone desktop packages, see the [0.3 alpha release notes and downloads](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md).

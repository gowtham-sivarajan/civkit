# CivKit 0.2.0 Windows candidates

> **Provenance:** First drafted by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-03 00:41 IST — last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-04 16:53 IST.

> **Implementation complete. Awaiting final reviews.** These unreleased ZIPs are for in-host testing
> in AutoCAD 2027 and Civil 3D 2027.

These ZIPs contain the Windows x64 binaries built with .NET SDK 10.0.404 from commit
[`9b4d861`](https://github.com/gowtham-sivarajan/civkit/commit/9b4d861c464b8c50d21d0cc95c5b705837cd3018).
Both plugin builds completed with zero warnings and errors, and the Windows managed smoke test passed
on DXF fixtures F1–F5. Fresh Rust and Python dependency audits passed. Use these packages for the pending
AutoCAD 2027 and Civil 3D 2027 acceptance checks.
[SDK build and packaging run](https://github.com/gowtham-sivarajan/civkit/actions/runs/47045909742).

| File | Contents |
|---|---|
| [AutoCAD candidate ZIP](civkit-0.2.0-autocad-windows-x64-unverified.zip) | AutoCAD 2027 plugin and native CivKit DLL |
| [Civil 3D candidate ZIP](civkit-0.2.0-civil3d-windows-x64-unverified.zip) | Civil 3D 2027 plugin and native CivKit DLL |
| [SHA256SUMS.txt](SHA256SUMS.txt) | SHA-256 digests for these two ZIPs |

See the [draft release notes](../../docs/RELEASE_NOTES_v0.2.0.md) and
[acceptance checklist](../../integrations/autocad/README.md#in-host-acceptance-checklist).
For standalone desktop packages, see the [0.3 alpha download matrix](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md).

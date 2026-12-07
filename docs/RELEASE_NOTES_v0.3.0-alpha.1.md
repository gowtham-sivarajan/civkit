# CivKit Desktop 0.3.0-alpha.1

> **Provenance:** OpenAI Codex (GPT-6, runtime model ID unavailable) — first drafted 2026-12-04 16:50 IST — last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-07.

The updated desktop alpha installers are available from [Desktop installers run 47790699364](https://github.com/gowtham-sivarajan/civkit/actions/runs/47790699364).
They were built from [`7b8b35f`](https://github.com/gowtham-sivarajan/civkit/commit/7b8b35f8e1a86e9cd3d8c1d99b5a2f8c6135215f)
on `main`, with the expanded calculations and Clippy/Python corrections. The final checks passed on `eb5bf94`, which
also updates the two calculation-workspace lockfiles for the security audit.

## Download and architecture coverage

| Platform | Native architecture | GitHub Actions artifact |
|---|---|---|
| Windows | x64 (Intel and AMD) | [NSIS setup EXE with offline WebView2](https://github.com/gowtham-sivarajan/civkit/actions/runs/47790699364/artifacts/16046749836) |
| macOS | x64 and ARM64 (Intel and Apple Silicon) | [Universal DMG](https://github.com/gowtham-sivarajan/civkit/actions/runs/47790699364/artifacts/16047695038) |
| Linux | x64 (Intel and AMD) | [DEB and AppImage](https://github.com/gowtham-sivarajan/civkit/actions/runs/47790699364/artifacts/16046149341) |

The current matrix covers 64-bit builds. The 32-bit x86 (x32) target and native Windows and Linux ARM64 targets
have no desktop artifacts. Windows 11 on Arm provides x64 emulation. CivKit's setup has yet to be verified under
emulation. [Windows on Arm documentation](https://learn.microsoft.com/en-us/windows/arm/apps-on-arm-x86-emulation)

Sign in to GitHub, open the workflow run, and download the appropriate ZIP from **Artifacts**. Each ZIP contains the
platform's packages and a `SHA256SUMS.txt` file. Use the checksum file to verify the extracted packages. GitHub Actions
artifacts expire, so the workflow run is the reference for availability.
[GitHub artifact download instructions](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts)

## What is in the alpha

- Eleven registry-generated calculation worksheets with worked results.
- DXF plan views with layer selection, quantities, grouped findings, and CSV schedule exports.
- Local SQLite history for calculations and drawing reports.
- Text sizing, reduced-motion controls, and locally bundled assets.
- An Apps page with setup for MCP, Jupyter, MATLAB, IDLE, and the platform editor. Windows and Linux include
  the VS Code VSIX. The Mac installer includes the Xcode extension source archive for a signed build in Xcode.
  IDLE uses the CivKit Python wheel and the existing Python shell.

## Verification and remaining checks

The updated installer workflow passed all four desktop tests on each of Windows, macOS, and Linux. The Rust CI,
Python wheel matrix, CodeQL, fuzz, and security-audit workflows also passed after the calculation and lockfile fixes.
Local Windows checks covered native CSV Save As, the Python setup controls, and IDLE shell startup and restart. A
separate live Windows test passed with the VSIX built from the integration source and the CivKit 0.2.0 wheel.
[VS Code verification](../integrations/vscode/README.md)

Clean-machine installation, end-to-end offline acceptance, accessibility checks, the signed Xcode extension test,
and macOS Developer ID signing and notarization are still open.
[Acceptance criteria](../planning/ACCEPTANCE_CRITERIA.md)

CivKit results support, and do not replace, the judgement of a qualified engineer.

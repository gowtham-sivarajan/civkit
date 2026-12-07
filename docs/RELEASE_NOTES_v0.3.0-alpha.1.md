# CivKit Desktop 0.3.0-alpha.1

> **Provenance:** OpenAI Codex (GPT-6.2 Sol, `gpt-6.2-sol`) — first drafted 2026-12-04 16:50 IST — last edited 2026-12-07.

Released 2026-12-07. The installers were built by [Desktop installers run 47790699364](https://github.com/gowtham-sivarajan/civkit/actions/runs/47790699364)
from [`7b8b35f`](https://github.com/gowtham-sivarajan/civkit/commit/7b8b35f8e1a86e9cd3d8c1d99b5a2f8c6135215f),
with the expanded calculations and Clippy/Python corrections. The final CI, Python, CodeQL, fuzz, and security checks
passed on `eb5bf94`. The [tagged source](https://github.com/gowtham-sivarajan/civkit/tree/v0.3.0-alpha.1)
includes the release documentation.

## Download and architecture coverage

| Platform | Native architecture | Permanent release download |
|---|---|---|
| Windows | x64 (Intel and AMD) | [Installer ZIP](https://github.com/gowtham-sivarajan/civkit/releases/download/v0.3.0-alpha.1/civkit-0.3.0-alpha.1-windows-x64.zip) |
| macOS | x64 and ARM64 (Intel and Apple Silicon) | [Universal DMG ZIP](https://github.com/gowtham-sivarajan/civkit/releases/download/v0.3.0-alpha.1/civkit-0.3.0-alpha.1-macos-universal.zip) |
| Linux | x64 (Intel and AMD) | [DEB and AppImage ZIP](https://github.com/gowtham-sivarajan/civkit/releases/download/v0.3.0-alpha.1/civkit-0.3.0-alpha.1-linux-x64.zip) |

The current matrix covers 64-bit builds. The 32-bit x86 (x32) target and native Windows and Linux ARM64 targets
have no desktop artifacts. Windows 11 on Arm provides x64 emulation. CivKit's setup has yet to be verified under
emulation. [Windows on Arm documentation](https://learn.microsoft.com/en-us/windows/arm/apps-on-arm-x86-emulation)

Each release ZIP contains the platform's installer package or packages and a `SHA256SUMS.txt` file. Verify the
extracted packages against that file. The original, expiring CI artifacts remain available from
[the installer workflow run](https://github.com/gowtham-sivarajan/civkit/actions/runs/47790699364).

## What is in the alpha

- Eleven registry-generated calculation worksheets with worked results.
- DXF plan views with layer selection, quantities, grouped findings, and CSV schedule exports.
- Local SQLite history for calculations and drawing reports.
- Text sizing, reduced-motion controls, and locally bundled assets.
- An Apps page with setup for MCP, Jupyter, MATLAB, IDLE, and the platform editor. Windows and Linux include
  the VS Code VSIX. The Mac installer includes the Xcode extension source archive for a signed build in Xcode.
  IDLE uses the CivKit Python wheel and the existing Python shell.

## Verification and remaining checks

The installer workflow passed all four desktop tests on each of Windows, macOS, and Linux. The Rust CI,
Python wheel matrix, CodeQL, fuzz, and security-audit workflows also passed after the calculation and lockfile fixes.
Local Windows checks covered native CSV Save As, the Python setup controls, and IDLE shell startup and restart. A
separate live Windows test passed with the VSIX built from the integration source and the CivKit 0.2.0 wheel.
[VS Code verification](../integrations/vscode/README.md)

This is an alpha release. Clean-machine installation, end-to-end offline acceptance, accessibility checks, the signed
Xcode extension test, and macOS Developer ID signing and notarization remain open before a stable release.
[Acceptance criteria](../planning/ACCEPTANCE_CRITERIA.md)

CivKit results support, and do not replace, the judgement of a qualified engineer.

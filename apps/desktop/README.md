# CivKit desktop

> **Provenance:** First edited by OpenAI Codex (GPT-6.2 Sol, `gpt-6.2-sol`), 2026-12-08 — last edited 2026-12-11 IST.

**Status: 0.3.0 package manifests aligned for the pending stable release (`v0.3.0-alpha.1` remains the published alpha).**

The v0.3 desktop app uses the Tauri 2 shell and the repository's Rust drawing and calculation engines (15 registered
calculations in the working tree, adding `structural.beam.{cantilever,overhanging,fixed_ended,continuous}` v1 alongside
full Darcy–Weisbach and beam equation traces, 33 bundled reference scenarios including `C17` and `C19`, transparent
human-review status badges for all 15 reviewed calculations, scoped multi-span table/trace
hover highlighting, conditional input hints, all-15-calc VS Code and MATLAB previews, and updated domain unit dropdowns). The
checked-in `Cargo.toml` / `package.json` manifests now carry `0.3.0` for the pending stable release; rebuilt installers and live host checks remain open.

## Build and check

Use the Tauri 2 prerequisites for your OS. On Windows use an x64 Visual Studio Developer PowerShell with
the MSVC build tools and Windows SDK. The app uses WebView2 and Windows' SQLite library (WinSQLite).
On macOS it uses the system SQLite library. On Linux install the SQLite development library as well as the
Tauri dependencies (for example `libsqlite3-dev` on Debian and Ubuntu).

Run from `apps/desktop`:

```powershell
npm ci
npm test
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml --features custom-protocol
npm run tauri -- build --no-bundle
```

After the dependencies are available locally, use `CARGO_NET_OFFLINE=true` (or
`$env:CARGO_NET_OFFLINE = 'true'` in PowerShell) for the native build. The production UI and fonts use
local assets and system fallbacks. `npm run tauri -- dev` starts the development app.

## Released installers

The [0.3.0-alpha.1 release](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md) provides permanent installer downloads
and their package checksums. The [Desktop installers workflow](../../.github/workflows/desktop-installers.yml)
continues to build and verify packages.

| Platform | Package |
|---|---|
| Windows x64 | NSIS installer with the offline WebView2 installer |
| macOS Intel and Apple Silicon | Universal DMG |
| Linux x64 | Debian package and AppImage built on Ubuntu 22.04 |

This matrix covers 64-bit architectures, with native ARM64 on macOS. Windows and Linux candidates currently target x64.
The Windows setup under x64 emulation on Windows 11 Arm still needs verification.

To bundle a candidate locally, first run `python tools/package_desktop_integrations.py` from the repository root.
For any target platform, build the CPython 3.11+ ABI3 wheel with maturin and the stdio server with
`cargo build --locked --release -p civkit-mcp`. Pass the files to the staging script with
`--wheel` and `--mcp` (`--windows-wheel` and `--windows-mcp` remain accepted aliases on Windows). When a
`CivKit.mltbx` built with `buildCivKitToolbox` is available, pass it with `--matlab-toolbox` to include the
installable add-on. The build always includes the MATLAB source ZIP. Note that Desktop reads whichever CAD `-unverified`
ZIPs are present under `release-candidates/v0.2.0-unverified/`.
Then run `npm run tauri -- build --ci --config ../../dist/desktop-integrations/tauri-resources.json -- --locked`
from `apps/desktop` on the target OS. For a universal Mac bundle, install the Rust targets
`aarch64-apple-darwin` and `x86_64-apple-darwin` and add `--target universal-apple-darwin` before
the final `-- --locked`. Linux AppImage builds also need `patchelf`.

Test packages should be installed on a clean system and checked offline. Run a worksheet, import a DXF,
save its CSV with the native picker, and restart CivKit to reopen both history entries. Public macOS
distribution also requires Developer ID signing and notarization.
On 2026-12-11, isolated-profile Windows x64 WebView2 CDP verification on the compiled `civkit-desktop.exe` exercised all 15 calculation forms, `F3` DXF analysis, CSV export (`BUILDING`), SQLite restart persistence and UI reopen of both calculation and drawing history, strict CSP with zero non-local network requests, keyboard `Tab` focus traversal, 216 visible controls with non-empty accessible names across five screens, 3 text sizes (`16px`–`20px`), `data-motion="off"`, and emulated `forced-colors`/`prefers-reduced-motion`. Clean-machine multi-OS installs (macOS/Linux), native file-picker UI, and screen-reader (NVDA/VoiceOver) verification remain open before a stable release.

## Python editors

**Apps → Python** includes IDLE setup, an environment check, and a launcher for the text-only shell extension.
Build and install the CivKit Python wheel from `bindings/python` into a Python environment with IDLE and Tk.
The shell exposes `civkit` whenever it starts or restarts. You can also launch it with `python -m civkit_idle`.

The editor buttons show VS Code on Windows and Linux, and Xcode on macOS. From the repository root, run
`python tools/package_python_editors.py` to create the packages in `dist/python-editors`.
CivKit finds packages automatically when running from the checkout. To include the host's package in a Tauri bundle,
use the installer staging command above. The Windows x64 installer also supplies the CivKit wheel used by IDLE,
VS Code, Jupyter and MATLAB. For offline setup, run `python -m pip install --no-index --no-deps` with the saved wheel
path using the Python executable selected in the host. JupyterLab or Jupyter Notebook comes from your Python environment.
Use **Apps → Jupyter → Setup & settings** to save the example notebooks and their DXF fixture.
See the [VS Code installation guide](../../integrations/vscode/README.md) and
the [Xcode build and signing guide](../../integrations/xcode/README.md).

## CAD and MCP setup on Windows

In **Apps**, open **Setup & install** on the AutoCAD or Civil 3D card to save that host's CivKit 0.2.0 ZIP.
The ZIPs target the 2027 Windows x64 hosts and remain candidates pending Autodesk host verification.
**Apps → AI assistant → MCP integration** finds the bundled `civkit-mcp.exe` and generates the chosen client's
local stdio configuration.

## Recent work

CivKit saves successful calculations submitted with Calculate and drawings opened from disk. Recent work shows
the newest entries first and paginates older entries. The bundled reference inputs and drawing samples are
available separately. Opening a saved entry leaves its timestamp and original result intact. Saved drawing
reports retain the original CSV schedule and reopen without reading the source DXF.

History is stored locally in `history.sqlite3` under Tauri's app-local data directory for `com.civkit.desktop`.
On Windows this is typically `%LOCALAPPDATA%\com.civkit.desktop`. The database contains calculation inputs and
outputs, drawing paths, reports and CSV schedules.

## Desktop orb

Turn on **Desktop orb** from **Apps**. Its activity bar follows the work in the CivKit window.

| Form | When it appears |
|---|---|
| Idle | CivKit is ready for the next task. |
| Waiting (yellow) | A running workflow needs input, such as a DXF file or a CSV destination. |
| Working | CivKit is performing a task or keeping a calculation result ready to use. |
| Error (red) | A task failed or the engine refused the inputs. |

When the bar says **Result ready**, select **View value** to choose an output. **Copy value** copies its
unrounded value and unit. The current result stays available while you switch pages. Editing its worksheet
inputs removes it from the orb until the inputs match a valid result again. Motion settings control the
state transitions and animation.

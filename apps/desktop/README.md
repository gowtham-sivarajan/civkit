# CivKit desktop

> **Provenance:** last edited by OpenAI Codex (GPT-6, runtime model ID unavailable), 2026-12-04 18:02 IST.

**Status: In progress (v0.3 alpha).**

The v0.3 desktop app uses the Tauri 2 shell and the repository's Rust drawing and calculation engines.
The checked-in source currently identifies itself as `0.3.0-alpha.1`.

## Build and check

Use the Tauri 2 prerequisites for your OS. On Windows use an x64 Visual Studio Developer PowerShell with
the MSVC build tools and Windows SDK. The app uses WebView2 and Windows' SQLite library (WinSQLite).
On macOS it uses the system SQLite library. On Linux install the SQLite development library as well as the
Tauri dependencies (for example `libsqlite3-dev` on Debian and Ubuntu).

Run from `apps/desktop`:

```powershell
npm ci
npm run build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo test --locked --manifest-path src-tauri/Cargo.toml --features custom-protocol
npm run tauri -- build --no-bundle
```

After the dependencies are available locally, use `CARGO_NET_OFFLINE=true` (or
`$env:CARGO_NET_OFFLINE = 'true'` in PowerShell) for the native build. The production UI and fonts use
local assets and system fallbacks. `npm run tauri -- dev` starts the development app.

## Installer candidates

The [Desktop installers workflow](../../.github/workflows/desktop-installers.yml) builds candidate packages
and uploads their SHA-256 checksums with the artifacts.
[Download the 0.3.0-alpha.1 installers](../../docs/RELEASE_NOTES_v0.3.0-alpha.1.md)

| Platform | Package |
|---|---|
| Windows x64 | NSIS installer with the offline WebView2 installer |
| macOS Intel and Apple Silicon | Universal DMG |
| Linux x64 | Debian package and AppImage built on Ubuntu 22.04 |

This matrix covers 64-bit architectures, with native ARM64 on macOS. Windows and Linux candidates currently target x64.
The Windows setup under x64 emulation on Windows 11 Arm still needs verification.

To bundle a candidate locally, first run `python tools/package_python_editors.py` from the repository root.
Then run `npm run tauri -- build --ci --config ../../dist/python-editors/tauri-resources.json -- --locked`
from `apps/desktop` on the target OS. For a universal Mac bundle, install the Rust targets
`aarch64-apple-darwin` and `x86_64-apple-darwin` and add `--target universal-apple-darwin` before
the final `-- --locked`. Linux AppImage builds also need `patchelf`.

Test packages should be installed on a clean system and checked offline. Run a worksheet, import a DXF,
save its CSV with the native picker, and restart CivKit to reopen both history entries. Public macOS
distribution also requires Developer ID signing and notarization.
The [first installer run](https://github.com/gowtham-sivarajan/civkit/actions/runs/47312049784) passed four desktop
tests on each platform. The clean-machine install checks remain open.

## Python editors

**Apps → Python** includes IDLE setup, an environment check, and a launcher for the text-only shell extension.
Build and install the CivKit Python wheel from `bindings/python` into a Python environment with IDLE and Tk.
The shell exposes `civkit` whenever it starts or restarts. You can also launch it with `python -m civkit_idle`.

The editor buttons show VS Code on Windows and Linux, and Xcode on macOS. From the repository root, run
`python tools/package_python_editors.py` to create the packages in `dist/python-editors`.
CivKit finds packages automatically when running from the checkout. To include the host's package in a Tauri bundle,
run `npm run tauri -- build --config ../../dist/python-editors/tauri-resources.json` from `apps/desktop`.
See the [VS Code installation guide](../../integrations/vscode/README.md) and
the [Xcode build and signing guide](../../integrations/xcode/README.md).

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

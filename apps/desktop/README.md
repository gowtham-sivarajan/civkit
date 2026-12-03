# CivKit desktop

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

## Recent work

CivKit saves successful calculations submitted with Calculate and drawings opened from disk. Recent work shows
the newest entries first and paginates older entries. The bundled reference inputs and drawing samples are
available separately. Opening a saved entry leaves its timestamp and original result intact. Saved drawing
reports retain the original CSV schedule and reopen without reading the source DXF.

History is stored locally in `history.sqlite3` under Tauri's app-local data directory for `com.civkit.desktop`.
On Windows this is typically `%LOCALAPPDATA%\com.civkit.desktop`. The database contains calculation inputs and
outputs, drawing paths, reports and CSV schedules.
